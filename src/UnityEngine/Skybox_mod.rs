use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Skybox")]
cordl_type! {
    #[il2cpp("UnityEngine", "Skybox", feature = "UnityEngine+Skybox")]
    class Skybox: crate::UnityEngine::Behaviour, marker = UnityObject {
        methods {
            inst fn get_material() -> __il::Gc<crate::UnityEngine::Material>;
            static fn get_material_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
        }
    }
}
