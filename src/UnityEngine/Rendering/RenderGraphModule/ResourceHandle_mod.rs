use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+ResourceHandle")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "ResourceHandle", feature = "UnityEngine+Rendering+RenderGraphModule+ResourceHandle")]
    struct ResourceHandle {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>,
        }
        fields {
            pub m_Value: u32,
            pub m_Version: i32,
            pub _type_k__BackingField: crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceType,
        }
        consts {
            kIndexMask: u32 = 65535u32;
            kValidityMask: u32 = 4294901760u32;
        }
        methods {
            inst fn Equals(hdl: crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle) -> bool;
            inst fn IsNull() -> bool;
            inst fn IsValid() -> bool;
            static fn NewFrame(executionIndex: i32);
            inst fn _ctor_ByRef_i32_1(h: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>, version: i32) = ".ctor";
            inst fn _ctor_i32_RenderGraphResourceType__cordl_bool0(value: i32, _cordl_type: crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceType, shared: bool) = ".ctor";
            inst fn get_IsVersioned() -> bool;
            inst fn get_iType() -> i32;
            inst fn get_index() -> i32;
            inst fn get_type() -> crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceType;
            inst fn get_version() -> i32;
            inst fn set_type(value: crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceType);
            inst fn set_version(value: i32);
        }
    }
}
