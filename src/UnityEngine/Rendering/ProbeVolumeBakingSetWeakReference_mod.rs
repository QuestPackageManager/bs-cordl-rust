use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeVolumeBakingSetWeakReference")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeVolumeBakingSetWeakReference", feature = "UnityEngine+Rendering+ProbeVolumeBakingSetWeakReference")]
    class ProbeVolumeBakingSetWeakReference: __il::Il2CppObject {
        fields {
            pub m_InstanceID: i32,
        }
        methods {
            inst fn Get() -> __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeBakingSet>;
            inst fn IsLoaded() -> bool;
            ctor fn New_1();
            ctor fn New_ProbeVolumeBakingSet0(bakingSet: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeBakingSet>);
            inst fn Set(bakingSet: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeBakingSet>);
            inst fn Unload();
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_ProbeVolumeBakingSet0(bakingSet: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeBakingSet>) = ".ctor";
        }
    }
}
