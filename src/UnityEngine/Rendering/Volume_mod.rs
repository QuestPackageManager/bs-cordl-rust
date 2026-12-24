use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Volume")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "Volume", feature = "UnityEngine+Rendering+Volume")]
    class Volume: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::UnityEngine::Rendering::IVolume,
        }
        fields {
            pub m_IsGlobal: bool,
            pub priority: f32,
            pub blendDistance: f32,
            pub weight: f32,
            pub sharedProfile: __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>,
            pub m_Colliders: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Collider>>>,
            pub m_CachedGameObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub m_PreviousLayer: i32,
            pub m_PreviousPriority: f32,
            pub m_InternalProfile: __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>,
        }
        methods {
            inst fn HasInstantiatedProfile() -> bool;
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn OnValidate();
            inst fn Update();
            inst fn UpdateColliders();
            inst fn UpdateLayer();
            inst fn UpdatePriority();
            inst fn _ctor() = ".ctor";
            inst fn get_cachedGameObject() -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn get_colliders() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Collider>>>;
            inst fn get_isGlobal() -> bool;
            inst fn get_profile() -> __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>;
            inst fn get_profileRef() -> __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>;
            inst fn set_isGlobal(value: bool);
            inst fn set_profile(value: __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>);
        }
    }
}
