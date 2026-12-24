use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TextureIntSwitchEventEffect")]
cordl_type! {
    #[il2cpp("", "TextureIntSwitchEventEffect", feature = "TextureIntSwitchEventEffect")]
    class TextureIntSwitchEventEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _materialPropertyBlockController: __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>,
            pub _texturePropertyName: __il::Gc<__il::Il2CppString>,
            pub _beatmapEventType: crate::GlobalNamespace::BasicBeatmapEventType,
            pub _defaultIndex: i32,
            pub _textureValueTuples: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::TextureIntSwitchEventEffect_TextureValueTuple>>,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _beatmapDataCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
            pub _texturePropertyId: i32,
            pub _valueToTextureMap: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::UnityEngine::Texture>>>,
        }
        types {
            #[cfg(feature = "TextureIntSwitchEventEffect+TextureValueTuple")]
            pub TextureValueTuple = crate::GlobalNamespace::TextureIntSwitchEventEffect_TextureValueTuple;
        }
        methods {
            inst fn HandleBasicBeatmapEventData(data: __il::Gc<crate::GlobalNamespace::BasicBeatmapEventData>);
            inst fn Initialize(beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn SetTextureByIndex(value: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_TextureIntSwitchEventEffect+TextureValueTuple")]
cordl_type! {
    #[il2cpp("", "TextureIntSwitchEventEffect/TextureValueTuple", feature = "TextureIntSwitchEventEffect+TextureValueTuple")]
    struct TextureIntSwitchEventEffect_TextureValueTuple {
        fields {
            pub value: i32,
            pub texture: __il::Gc<crate::UnityEngine::Texture>,
        }
    }
}
