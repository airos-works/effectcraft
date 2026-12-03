# air/OS Mobile Kit

`MobileKit.h` is Mobile Kit version 3 from the air/OS Haiku fork (MIT license), the header the
air/OS SDKs ship as `<MobileKit.h>`. A copy lets EffectCraft build with Haiku SDKs that predate
it. The host (`../host.cpp`) uses it for the mobile view: `PrepareWindow`,
`B_MOBILE_VIEW_CHANGED`, `TargetSize()`, `CurrentSkin()`, `ActionSheet` and `ShowToast`.

[Upstream header at 1b43406](https://github.com/airos-works/haiku/blob/1b434062978aed74ffa79a062faaf4d28b8966b5/headers/os/MobileKit.h)
