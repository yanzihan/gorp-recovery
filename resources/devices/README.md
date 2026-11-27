# resources/devices

The pictures the About page shows. `gorp-pack` puts
`resources/devices/<codename>.png` into the image as `gorp/device.png`,
and the page draws it in the device card.

- `p3q.png`, `b4q.png`, `y2q.png` — the three phones this source tree
  builds for; the build scripts read these by codename.
- `SM-*.png` — the library for phones to come, one per distinct render,
  named by the model code the settings show. Region variants that share
  a picture (SM-G9980 and SM-G998B, and the like) share the file.
- `原图/` — the pictures these were made from: Samsung's own product
  gallery renders, front and back, and the raw cuts. Nothing reads it;
  it stays so a picture can be redone without hunting the web again.
