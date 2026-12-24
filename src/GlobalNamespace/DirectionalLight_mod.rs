use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DirectionalLight")]
cordl_type! {
    #[il2cpp("", "DirectionalLight", feature = "DirectionalLight")]
    class DirectionalLight: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub color: crate::UnityEngine::Color,
            pub intensity: f32,
            pub radius: f32,
        }
        consts {
            kMaxLights: i32 = 5i32;
        }
        methods {
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn _ctor() = ".ctor";
            static fn get_lights() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::DirectionalLight>>>;
        }
    }
}
