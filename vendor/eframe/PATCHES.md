# Local eframe 0.37.0 patch

Source copied from the Cargo registry eframe 0.37.0 used by this project.
The upstream package retains its original license metadata.

In src/native/glow_integration.rs, hidden viewports submit their pending texture
updates on their own GL context even when no surface is drawn or swapped.
Updates for each texture retain their original sequence. Pending frees are
processed after updates. This prevents hidden parents retaining an older full
font texture upload while immediate children continue updating the shared texture.

Application-level atlas copies, content hashes and periodic repair uploads have
been removed. No font-atlas capacity change is included.

Windows compilation checked. Runtime coverage of tray-hidden parents, immediate
children, music track changes and CPU usage is pending.
