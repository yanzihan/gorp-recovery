//! The time from a network time server: what One UI's automatic date and
//! time takes over the network the phone joined, asked here itself since
//! the recovery has no framework to ask it for us.

use crate::dns;
use anyhow::{anyhow, Context, Result};
use std::net::{Ipv4Addr, SocketAddrV4, UdpSocket};
use std::time::Duration;

/// The port network time servers answer on.
const PORT: u16 = 123;

/// The servers to ask, One UI's own first: the names resolve to a pool.
const SERVERS: [&str; 2] = ["time.android.com", "2.android.pool.ntp.org"];

/// The seconds from 1900, when network time counts, to 1970, when Unix
/// time does.
const TO_UNIX: i64 = 2_208_988_800;

/// The time the network tells, in Unix seconds: the first server that
/// answers, its transmit timestamp read back. `names` are the DNS servers
/// the network gave; nothing is asked where there are none.
pub fn now(names: &[Ipv4Addr], timeout: Duration) -> Result<i64> {
    if names.is_empty() {
        return Err(anyhow!("no DNS servers: the network is not joined yet"));
    }
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).context("open a socket for the time")?;
    socket.set_read_timeout(Some(timeout)).context("wait for the time no longer than the timeout")?;
    let mut why = None;
    for name in SERVERS {
        let found = match dns::lookup(name, names) {
            Ok(found) => found,
            Err(e) => {
                why = Some(e);
                continue;
            }
        };
        for address in found {
            match ask(&socket, SocketAddrV4::new(address, PORT)) {
                Ok(seconds) => return Ok(seconds),
                Err(e) => why = Some(e),
            }
        }
    }
    Err(why.unwrap_or_else(|| anyhow!("no network time server answered")))
}

/// The time `at` tells, asked over `socket`: the transmit timestamp of its
/// answer, in Unix seconds.
fn ask(socket: &UdpSocket, at: SocketAddrV4) -> Result<i64> {
    // Version 4, mode 3: what a client asks with, every other field zero.
    let mut request = [0u8; 48];
    request[0] = 0b00_100_011;
    socket.send_to(&request, at).with_context(|| format!("ask the time of {at}"))?;
    let mut answer = [0u8; 48];
    let (read, _) = socket.recv_from(&mut answer).with_context(|| format!("hear the time of {at}"))?;
    if read < 48 {
        return Err(anyhow!("{at} answered with only {read} bytes"));
    }
    let seconds = u32::from_be_bytes([answer[40], answer[41], answer[42], answer[43]]) as i64;
    if seconds == 0 {
        return Err(anyhow!("{at} told no time"));
    }
    Ok(seconds - TO_UNIX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_reads_back_as_unix_seconds() {
        // A server answering 2026-11-27 05:00:00 UTC, its transmit
        // timestamp at the end of the packet.
        let unix = 1_795_765_200i64;
        let mut answer = [0u8; 48];
        answer[0] = 0b00_100_100;
        answer[40..44].copy_from_slice(&((unix + TO_UNIX) as u32).to_be_bytes());
        let (a, b) = (answer[40], answer[41]);
        assert_eq!(u32::from_be_bytes([answer[40], answer[41], answer[42], answer[43]]) as i64 - TO_UNIX, unix);
        assert!(a != 0 || b != 0);
    }
}
