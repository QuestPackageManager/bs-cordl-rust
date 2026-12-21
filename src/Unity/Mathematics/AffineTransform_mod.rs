use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Mathematics+AffineTransform")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "AffineTransform", feature = "Unity+Mathematics+AffineTransform")]
    struct AffineTransform {
        implements {
            crate::System::IEquatable_1<crate::Unity::Mathematics::AffineTransform>,
            crate::System::IFormattable,
        }
        fields {
            pub rs: crate::Unity::Mathematics::float3x3,
            pub t: crate::Unity::Mathematics::float3,
        }
        methods {
            inst fn Equals_AffineTransform0(rhs: crate::Unity::Mathematics::AffineTransform) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(o: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider1(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor_RigidTransform4(rigid: crate::Unity::Mathematics::RigidTransform) = ".ctor";
            inst fn _ctor_float3_float3x3_2(translation: crate::Unity::Mathematics::float3, rotationScale: crate::Unity::Mathematics::float3x3) = ".ctor";
            inst fn _ctor_float3_quaternion0(translation: crate::Unity::Mathematics::float3, rotation: crate::Unity::Mathematics::quaternion) = ".ctor";
            inst fn _ctor_float3_quaternion_float3_1(translation: crate::Unity::Mathematics::float3, rotation: crate::Unity::Mathematics::quaternion, scale: crate::Unity::Mathematics::float3) = ".ctor";
            inst fn _ctor_float3x3_3(rotationScale: crate::Unity::Mathematics::float3x3) = ".ctor";
            inst fn _ctor_float3x4_5(m: crate::Unity::Mathematics::float3x4) = ".ctor";
            inst fn _ctor_float4x4_6(m: crate::Unity::Mathematics::float4x4) = ".ctor";
            static fn op_Implicit_AffineTransform0(m: crate::Unity::Mathematics::AffineTransform) -> crate::Unity::Mathematics::float3x4 = "op_Implicit";
            static fn op_Implicit_AffineTransform1(m: crate::Unity::Mathematics::AffineTransform) -> crate::Unity::Mathematics::float4x4 = "op_Implicit";
        }
    }
}
