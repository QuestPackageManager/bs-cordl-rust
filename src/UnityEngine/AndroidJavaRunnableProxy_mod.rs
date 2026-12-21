use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AndroidJavaRunnableProxy")]
cordl_type! {
    #[il2cpp("UnityEngine", "AndroidJavaRunnableProxy", feature = "UnityEngine+AndroidJavaRunnableProxy")]
    class AndroidJavaRunnableProxy: crate::UnityEngine::AndroidJavaProxy {
        fields {
            pub mRunnable: __il::Gc<crate::UnityEngine::AndroidJavaRunnable>,
        }
        methods {
            virtual(6) fn Invoke(methodName: __il::Gc<__il::Il2CppString>, javaArgs: crate::System::IntPtr) -> crate::System::IntPtr;
            ctor fn New(runnable: __il::Gc<crate::UnityEngine::AndroidJavaRunnable>);
            inst fn _ctor(runnable: __il::Gc<crate::UnityEngine::AndroidJavaRunnable>) = ".ctor";
            inst fn run();
        }
    }
}
