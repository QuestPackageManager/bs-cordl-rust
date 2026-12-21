use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Cache+RequestCacheLevel")]
cordl_type! {
    #[il2cpp("System.Net.Cache", "RequestCacheLevel")]
    enum RequestCacheLevel: i32 {
        BypassCache = 1i32,
        CacheIfAvailable = 3i32,
        CacheOnly = 2i32,
        Default = 0i32,
        NoCacheNoStore = 6i32,
        Reload = 5i32,
        Revalidate = 4i32,
    }
}
