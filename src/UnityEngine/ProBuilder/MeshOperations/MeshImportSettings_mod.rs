use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+MeshOperations+MeshImportSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.MeshOperations", "MeshImportSettings", feature = "UnityEngine+ProBuilder+MeshOperations+MeshImportSettings")]
    class MeshImportSettings: __il::Il2CppObject {
        fields {
            pub m_Quads: bool,
            pub m_Smoothing: bool,
            pub m_SmoothingThreshold: f32,
        }
        methods {
            ctor fn New();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            inst fn get_quads() -> bool;
            inst fn get_smoothing() -> bool;
            inst fn get_smoothingAngle() -> f32;
            inst fn set_quads(value: bool);
            inst fn set_smoothing(value: bool);
            inst fn set_smoothingAngle(value: f32);
        }
    }
}
