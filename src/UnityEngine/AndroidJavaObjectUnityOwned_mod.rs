use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AndroidJavaObjectUnityOwned")]
cordl_type! {
    #[il2cpp("UnityEngine", "AndroidJavaObjectUnityOwned", feature = "UnityEngine+AndroidJavaObjectUnityOwned")]
    class AndroidJavaObjectUnityOwned: crate::UnityEngine::AndroidJavaObject {
        methods {
            virtual(5) fn Dispose(disposing: bool);
            ctor fn New(jobject: crate::System::IntPtr);
            inst fn _ctor(jobject: crate::System::IntPtr) = ".ctor";
        }
    }
}
