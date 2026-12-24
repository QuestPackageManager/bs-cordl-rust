use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Tayx+Graphy+Ram+G_RamMonitor")]
cordl_type! {
    #[il2cpp("Tayx.Graphy.Ram", "G_RamMonitor", feature = "Tayx+Graphy+Ram+G_RamMonitor")]
    class G_RamMonitor: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _AllocatedRam_k__BackingField: f32,
            pub _ReservedRam_k__BackingField: f32,
            pub _MonoRam_k__BackingField: f32,
        }
        methods {
            inst fn Init();
            ctor fn New();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get_AllocatedRam() -> f32;
            inst fn get_MonoRam() -> f32;
            inst fn get_ReservedRam() -> f32;
            inst fn set_AllocatedRam(value: f32);
            inst fn set_MonoRam(value: f32);
            inst fn set_ReservedRam(value: f32);
        }
    }
}
