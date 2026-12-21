use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+UnwrapParameters")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "UnwrapParameters", feature = "UnityEngine+ProBuilder+UnwrapParameters")]
    class UnwrapParameters: __il::Il2CppObject {
        fields {
            pub m_HardAngle: f32,
            pub m_PackMargin: f32,
            pub m_AngleError: f32,
            pub m_AreaError: f32,
        }
        consts {
            k_AngleError: f32 = 8f32;
            k_AreaError: f32 = 15f32;
            k_HardAngle: f32 = 88f32;
            k_PackMargin: f32 = 20f32;
        }
        methods {
            ctor fn New_0();
            ctor fn New_UnwrapParameters1(other: __il::Gc<crate::UnityEngine::ProBuilder::UnwrapParameters>);
            inst fn Reset();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_UnwrapParameters1(other: __il::Gc<crate::UnityEngine::ProBuilder::UnwrapParameters>) = ".ctor";
            inst fn get_angleError() -> f32;
            inst fn get_areaError() -> f32;
            inst fn get_hardAngle() -> f32;
            inst fn get_packMargin() -> f32;
            inst fn set_angleError(value: f32);
            inst fn set_areaError(value: f32);
            inst fn set_hardAngle(value: f32);
            inst fn set_packMargin(value: f32);
        }
    }
}
