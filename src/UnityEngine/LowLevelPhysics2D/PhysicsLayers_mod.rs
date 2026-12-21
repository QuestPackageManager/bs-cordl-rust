use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsLayers")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsLayers", feature = "UnityEngine+LowLevelPhysics2D+PhysicsLayers")]
    struct PhysicsLayers, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        types {
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsLayers+LayerNames")]
            pub LayerNames = crate::UnityEngine::LowLevelPhysics2D::PhysicsLayers_LayerNames;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsLayers+LayerNames")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsLayers/LayerNames", feature = "UnityEngine+LowLevelPhysics2D+PhysicsLayers+LayerNames")]
    class PhysicsLayers_LayerNames: __il::Il2CppObject {
        implements {
            crate::UnityEngine::ISerializationCallbackReceiver,
        }
        fields {
            pub m_Names: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub m_NameMap: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, i32>>,
        }
        methods {
            ctor fn New();
            inst fn OnAfterDeserialize();
            inst fn OnBeforeSerialize();
            inst fn _ctor() = ".ctor";
            static fn get_DefaultLayerNames() -> __il::Gc<crate::UnityEngine::LowLevelPhysics2D::PhysicsLayers_LayerNames>;
            inst fn get_NameMap() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, i32>>;
            inst fn get_Names() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
        }
    }
}
