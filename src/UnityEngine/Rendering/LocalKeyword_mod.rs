use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+LocalKeyword")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "LocalKeyword", feature = "UnityEngine+Rendering+LocalKeyword")]
    struct LocalKeyword {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::LocalKeyword>,
        }
        fields {
            pub m_SpaceInfo: crate::UnityEngine::Rendering::LocalKeywordSpace,
            pub m_Name: __il::Gc<__il::Il2CppString>,
            pub m_Index: u32,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(o: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_LocalKeyword1(rhs: crate::UnityEngine::Rendering::LocalKeyword) -> bool = "Equals";
            static fn GetComputeShaderKeywordCount(shader: __il::Gc<crate::UnityEngine::ComputeShader>) -> u32;
            static fn GetComputeShaderKeywordCount_Injected(shader: crate::System::IntPtr) -> u32;
            static fn GetComputeShaderKeywordIndex(shader: __il::Gc<crate::UnityEngine::ComputeShader>, keyword: __il::Gc<__il::Il2CppString>) -> u32;
            static fn GetComputeShaderKeywordIndex_Injected(shader: crate::System::IntPtr, keyword: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> u32;
            virtual(2) fn GetHashCode() -> i32;
            static fn GetShaderKeywordCount(shader: __il::Gc<crate::UnityEngine::Shader>) -> u32;
            static fn GetShaderKeywordCount_Injected(shader: crate::System::IntPtr) -> u32;
            static fn GetShaderKeywordIndex(shader: __il::Gc<crate::UnityEngine::Shader>, keyword: __il::Gc<__il::Il2CppString>) -> u32;
            static fn GetShaderKeywordIndex_Injected(shader: crate::System::IntPtr, keyword: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> u32;
            static fn IsOverridable(kw: crate::UnityEngine::Rendering::LocalKeyword) -> bool;
            static fn IsOverridable_Injected(kw: __il::ByRef<crate::UnityEngine::Rendering::LocalKeyword>) -> bool;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_ComputeShader1(shader: __il::Gc<crate::UnityEngine::ComputeShader>, name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Shader0(shader: __il::Gc<crate::UnityEngine::Shader>, name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_isOverridable() -> bool;
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
