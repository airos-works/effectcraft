# air/OS Mobile Kit

`MobileKit.h` is Mobile Kit version 3 from the air/OS Haiku fork (MIT license), the header the
air/OS SDKs ship as `<MobileKit.h>`. A copy lets EffectCraft build with Haiku SDKs that predate
it. The host (`../host.cpp`) uses it for the mobile view: `PrepareWindow`,
`B_MOBILE_VIEW_CHANGED`, `TargetSize()`, `CurrentSkin()`, `ActionSheet` and `ShowToast`.

[Upstream header at fd6760ec84](https://github.com/airos-works/haiku/blob/fd6760ec84510e306821b638fffeb90de5fc1ca6/headers/os/MobileKit.h)

At `fd6760ec84` the window skin (`Detail::ThreadSkin()`) is kept in a Haiku TLS slot
(`tls_allocate()`/`tls_address()`, `<TLS.h>`) instead of a `static thread_local`: runtime_loader
has no static TLS block, and rustc's link of the host relaxed the `thread_local` access to a
`TPOFF64` relocation (fails to load against the air/OS SDK) or a local-exec `%fs:` access that
writes below the thread's slot array.
