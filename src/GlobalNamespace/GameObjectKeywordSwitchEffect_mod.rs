use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameObjectKeywordSwitchEffect")]
cordl_type! {
    #[il2cpp("", "GameObjectKeywordSwitchEffect", feature = "GameObjectKeywordSwitchEffect")]
    class GameObjectKeywordSwitchEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _defaultGameObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub _gameObjectKeywordItems: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::GameObjectKeywordSwitchEffect_GameObjectKeywordItem>>>,
        }
        types {
            #[cfg(feature = "GameObjectKeywordSwitchEffect+GameObjectKeywordItem")]
            pub GameObjectKeywordItem = crate::GlobalNamespace::GameObjectKeywordSwitchEffect_GameObjectKeywordItem;
        }
        methods {
            inst fn Initialize(beatmapData: __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_GameObjectKeywordSwitchEffect+GameObjectKeywordItem")]
cordl_type! {
    #[il2cpp("", "GameObjectKeywordSwitchEffect/GameObjectKeywordItem", feature = "GameObjectKeywordSwitchEffect+GameObjectKeywordItem")]
    class GameObjectKeywordSwitchEffect_GameObjectKeywordItem: __il::Il2CppObject {
        fields {
            pub gameObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub keyword: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
