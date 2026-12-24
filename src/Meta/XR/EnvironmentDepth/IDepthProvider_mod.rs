use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+EnvironmentDepth+IDepthProvider")]
cordl_type! {
    #[il2cpp("Meta.XR.EnvironmentDepth", "IDepthProvider", feature = "Meta+XR+EnvironmentDepth+IDepthProvider")]
    interface IDepthProvider, contract = IDepthProvider_Methods {
        methods {
            virtual(2) fn SetDepthEnabled(isEnabled: bool, removeHands: bool);
            virtual(3) fn TryGetUpdatedDepthTexture(depthTexture: __il::ByRefMut<__il::Gc<crate::UnityEngine::RenderTexture>>, frameDescriptors: __il::Gc<__il::Il2CppArray<crate::Meta::XR::EnvironmentDepth::DepthFrameDesc>>) -> bool;
            virtual(0) fn get_IsSupported() -> bool;
            virtual(1) fn set_RemoveHands(value: bool);
        }
    }
}
