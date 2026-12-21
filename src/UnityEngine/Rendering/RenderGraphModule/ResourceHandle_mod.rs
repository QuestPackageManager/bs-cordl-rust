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
            pub m_Type: crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceType,
        }
        consts {
            kIndexMask: u32 = 65535u32;
            kValidityMask: u32 = 4294901760u32;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_ResourceHandle0(hdl: crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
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
            static fn op_Equality(lhs: crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle, rhs: crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle) -> bool;
            static fn op_Inequality(lhs: crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle, rhs: crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle) -> bool;
        }
    }
}
