use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderingThreadingMode")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RenderingThreadingMode")]
    enum RenderingThreadingMode: i32 {
        Direct = 0i32,
        LegacyJobified = 3i32,
        MultiThreaded = 2i32,
        NativeGraphicsJobs = 4i32,
        NativeGraphicsJobsSplitThreading = 6i32,
        NativeGraphicsJobsWithoutRenderThread = 5i32,
        SingleThreaded = 1i32,
    }
}
