use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ColorArrayLightWithIds")]
cordl_type! {
    #[il2cpp("", "ColorArrayLightWithIds", feature = "ColorArrayLightWithIds")]
    class ColorArrayLightWithIds: crate::GlobalNamespace::LightWithIds, marker = UnityObject {
        fields {
            pub _colorArrayLightWithIds: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::ColorArrayLightWithIds_ColorArrayLightWithId>>>,
            pub _materialController: __il::Gc<crate::GlobalNamespace::MaterialController>,
            pub _materialPropertyBlockControllers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>>>,
            pub _colorsArrayPropertyName: __il::Gc<__il::Il2CppString>,
            pub _colorsArrayOffsetPropertyName: __il::Gc<__il::Il2CppString>,
            pub _colorsArrayPropertyId: i32,
            pub _colorsArrayOffsetPropertyId: i32,
            pub _colorsArray: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
        }
        types {
            #[cfg(feature = "ColorArrayLightWithIds+ColorArrayLightWithId")]
            pub ColorArrayLightWithId = crate::GlobalNamespace::ColorArrayLightWithIds_ColorArrayLightWithId;
        }
        methods {
            virtual(6) fn GetLightWithIds() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::LightWithIds_LightWithId>>>;
            inst fn HandleColorLightWithIdDidSetColor(index: i32, color: crate::UnityEngine::Color);
            ctor fn New();
            inst fn OnDestroy();
            virtual(5) fn OnEnable();
            virtual(7) fn ProcessNewColorData();
            inst fn RegisterArrayForColorChanges();
            inst fn SetColorArrayOffsetToMaterialPropertyBlocks();
            inst fn SetColorDataToMaterial();
            inst fn UnregisterArrayFromColorChanges();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_ColorArrayLightWithIds+ColorArrayLightWithId")]
cordl_type! {
    #[il2cpp("", "ColorArrayLightWithIds/ColorArrayLightWithId", feature = "ColorArrayLightWithIds+ColorArrayLightWithId")]
    class ColorArrayLightWithIds_ColorArrayLightWithId: crate::GlobalNamespace::LightWithIds_LightWithId {
        fields {
            pub _index: i32,
            pub didSetColorEvent: __il::Gc<crate::System::Action_2<i32, crate::UnityEngine::Color>>,
        }
        methods {
            virtual(11) fn ColorWasSet(newColor: crate::UnityEngine::Color);
            ctor fn New(index: i32, lightId: i32);
            inst fn _ctor(index: i32, lightId: i32) = ".ctor";
            inst fn add_didSetColorEvent(value: __il::Gc<crate::System::Action_2<i32, crate::UnityEngine::Color>>);
            inst fn remove_didSetColorEvent(value: __il::Gc<crate::System::Action_2<i32, crate::UnityEngine::Color>>);
        }
    }
}
