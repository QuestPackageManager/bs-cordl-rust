use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ScaleFunc")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ScaleFunc", feature = "UnityEngine+Rendering+ScaleFunc")]
    class ScaleFunc: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(_cordl_size: crate::UnityEngine::Vector2Int, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::UnityEngine::Vector2Int;
            virtual(13) fn Invoke(_cordl_size: crate::UnityEngine::Vector2Int) -> crate::UnityEngine::Vector2Int;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
