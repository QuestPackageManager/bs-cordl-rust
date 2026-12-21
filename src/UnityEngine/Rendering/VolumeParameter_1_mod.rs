use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+VolumeParameter_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "VolumeParameter`1", feature = "UnityEngine+Rendering+VolumeParameter_1")]
    class VolumeParameter_1<T>: crate::UnityEngine::Rendering::VolumeParameter, fields_at = 0x11 {
        implements {
            crate::System::IEquatable_1<__il::Gc<crate::UnityEngine::Rendering::VolumeParameter_1<T>>>,
        }
        fields {
            pub m_Value: T,
        }
        methods {
            virtual(12) fn Clone() -> __il::Gc<__il::Il2CppObject>;
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_VolumeParameter_1_0(other: __il::Gc<crate::UnityEngine::Rendering::VolumeParameter_1<T>>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(16) fn Interp_T_T1(from: T, to: T, t: f32) = "Interp";
            virtual(7) fn Interp_VolumeParameter_VolumeParameter0(from: __il::Gc<crate::UnityEngine::Rendering::VolumeParameter>, to: __il::Gc<crate::UnityEngine::Rendering::VolumeParameter>, t: f32) = "Interp";
            ctor fn New_0();
            ctor fn New_T__cordl_bool1(value: T, overrideState: bool);
            inst fn Override(x: T);
            virtual(8) fn SetValue(parameter: __il::Gc<crate::UnityEngine::Rendering::VolumeParameter>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_T__cordl_bool1(value: T, overrideState: bool) = ".ctor";
            virtual(14) fn get_value() -> T;
            static fn op_Equality(lhs: __il::Gc<crate::UnityEngine::Rendering::VolumeParameter_1<T>>, rhs: T) -> bool;
            static fn op_Explicit(prop: __il::Gc<crate::UnityEngine::Rendering::VolumeParameter_1<T>>) -> T;
            static fn op_Inequality(lhs: __il::Gc<crate::UnityEngine::Rendering::VolumeParameter_1<T>>, rhs: T) -> bool;
            virtual(15) fn set_value(value: T);
        }
    }
}
