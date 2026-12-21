use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+SpeedTreeWindManager")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SpeedTreeWindManager", feature = "UnityEngine+Rendering+SpeedTreeWindManager")]
    class SpeedTreeWindManager: __il::Il2CppObject {
        methods {
            static fn UpdateWindAndWriteBufferWindParams(renderersID: crate::System::ReadOnlySpan_1<i32>, windParams: crate::UnityEngine::Rendering::SpeedTreeWindParamsBufferIterator, history: bool);
            static fn UpdateWindAndWriteBufferWindParams_Injected(renderersID: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, windParams: __il::ByRef<crate::UnityEngine::Rendering::SpeedTreeWindParamsBufferIterator>, history: bool);
        }
    }
}
