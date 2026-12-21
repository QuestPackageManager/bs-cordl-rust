use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+HashFNV1A32")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "HashFNV1A32", feature = "UnityEngine+Rendering+HashFNV1A32")]
    struct HashFNV1A32 {
        fields {
            pub m_Hash: u32,
        }
        consts {
            k_OffsetBasis: u32 = 2166136261u32;
            k_Prime: u32 = 16777619u32;
        }
        methods {
            inst fn Append_ByRef0(input: __il::ByRef<i32>) = "Append";
            inst fn Append_ByRef1(input: __il::ByRef<u32>) = "Append";
            inst fn Append_ByRef2(input: __il::ByRef<bool>) = "Append";
            inst fn Append_ByRef3(input: __il::ByRef<f32>) = "Append";
            inst fn Append_ByRef4(input: __il::ByRef<f64>) = "Append";
            inst fn Append_ByRef5(input: __il::ByRef<crate::UnityEngine::Vector2>) = "Append";
            inst fn Append_ByRef6(input: __il::ByRef<crate::UnityEngine::Vector3>) = "Append";
            inst fn Append_ByRef7(input: __il::ByRef<crate::UnityEngine::Vector4>) = "Append";
            inst fn Append_Delegate9(del: __il::Gc<crate::System::Delegate>) = "Append";
            inst fn Append_T8<T>(input: T) = "Append";
            static fn Create() -> crate::UnityEngine::Rendering::HashFNV1A32;
            static fn GetFuncHashCode(del: __il::Gc<crate::System::Delegate>) -> i32;
            virtual(2) fn GetHashCode() -> i32;
            inst fn get_value() -> i32;
        }
    }
}
