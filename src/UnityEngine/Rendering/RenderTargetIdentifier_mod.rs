use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderTargetIdentifier")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RenderTargetIdentifier", feature = "UnityEngine+Rendering+RenderTargetIdentifier")]
    struct RenderTargetIdentifier {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::RenderTargetIdentifier>,
        }
        fields {
            pub m_Type: crate::UnityEngine::Rendering::BuiltinRenderTextureType,
            pub m_NameID: i32,
            pub m_InstanceID: i32,
            pub m_BufferPointer: crate::System::IntPtr,
            pub m_MipLevel: i32,
            pub m_CubeFace: crate::UnityEngine::CubemapFace,
            pub m_DepthSlice: i32,
        }
        consts {
            AllDepthSlices: i32 = -1i32;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_RenderTargetIdentifier0(rhs: crate::UnityEngine::Rendering::RenderTargetIdentifier) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_BuiltinRenderTextureType0(_cordl_type: crate::UnityEngine::Rendering::BuiltinRenderTextureType) = ".ctor";
            inst fn _ctor_Il2CppString1(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_RenderBuffer_i32_CubemapFace_i32_7(buf: crate::UnityEngine::RenderBuffer, mipLevel: i32, cubeFace: crate::UnityEngine::CubemapFace, depthSlice: i32) = ".ctor";
            inst fn _ctor_RenderTargetIdentifier_i32_CubemapFace_i32_4(renderTargetIdentifier: crate::UnityEngine::Rendering::RenderTargetIdentifier, mipLevel: i32, cubeFace: crate::UnityEngine::CubemapFace, depthSlice: i32) = ".ctor";
            inst fn _ctor_Texture5(tex: __il::Gc<crate::UnityEngine::Texture>) = ".ctor";
            inst fn _ctor_Texture_i32_CubemapFace_i32_6(tex: __il::Gc<crate::UnityEngine::Texture>, mipLevel: i32, cubeFace: crate::UnityEngine::CubemapFace, depthSlice: i32) = ".ctor";
            inst fn _ctor_i32_2(nameID: i32) = ".ctor";
            inst fn _ctor_i32_i32_CubemapFace_i32_3(nameID: i32, mipLevel: i32, cubeFace: crate::UnityEngine::CubemapFace, depthSlice: i32) = ".ctor";
            static fn op_Equality(lhs: crate::UnityEngine::Rendering::RenderTargetIdentifier, rhs: crate::UnityEngine::Rendering::RenderTargetIdentifier) -> bool;
            static fn op_Implicit_BuiltinRenderTextureType0(_cordl_type: crate::UnityEngine::Rendering::BuiltinRenderTextureType) -> crate::UnityEngine::Rendering::RenderTargetIdentifier = "op_Implicit";
            static fn op_Implicit_Il2CppString1(name: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::Rendering::RenderTargetIdentifier = "op_Implicit";
            static fn op_Implicit_Texture3(tex: __il::Gc<crate::UnityEngine::Texture>) -> crate::UnityEngine::Rendering::RenderTargetIdentifier = "op_Implicit";
            static fn op_Implicit_i32_2(nameID: i32) -> crate::UnityEngine::Rendering::RenderTargetIdentifier = "op_Implicit";
            static fn op_Inequality(lhs: crate::UnityEngine::Rendering::RenderTargetIdentifier, rhs: crate::UnityEngine::Rendering::RenderTargetIdentifier) -> bool;
        }
    }
}
