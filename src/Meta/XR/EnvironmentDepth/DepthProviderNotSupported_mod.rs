use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+EnvironmentDepth+DepthProviderNotSupported")]
cordl_type! {
    #[il2cpp("Meta.XR.EnvironmentDepth", "DepthProviderNotSupported", feature = "Meta+XR+EnvironmentDepth+DepthProviderNotSupported")]
    class DepthProviderNotSupported: __il::Il2CppObject {
        implements {
            crate::Meta::XR::EnvironmentDepth::IDepthProvider,
        }
        methods {
            inst fn Meta_XR_EnvironmentDepth_IDepthProvider_SetDepthEnabled(isEnabled: bool, removeHands: bool) = "Meta.XR.EnvironmentDepth.IDepthProvider.SetDepthEnabled";
            inst fn Meta_XR_EnvironmentDepth_IDepthProvider_TryGetUpdatedDepthTexture(depthTexture: __il::ByRefMut<__il::Gc<crate::UnityEngine::RenderTexture>>, frameDescriptors: __il::Gc<__il::Il2CppArray<crate::Meta::XR::EnvironmentDepth::DepthFrameDesc>>) -> bool = "Meta.XR.EnvironmentDepth.IDepthProvider.TryGetUpdatedDepthTexture";
            inst fn Meta_XR_EnvironmentDepth_IDepthProvider_get_IsSupported() -> bool = "Meta.XR.EnvironmentDepth.IDepthProvider.get_IsSupported";
            inst fn Meta_XR_EnvironmentDepth_IDepthProvider_set_RemoveHands(value: bool) = "Meta.XR.EnvironmentDepth.IDepthProvider.set_RemoveHands";
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
