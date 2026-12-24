use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightWithIds")]
cordl_type! {
    #[il2cpp("", "LightWithIds", feature = "LightWithIds")]
    class LightWithIds: crate::UnityEngine::MonoBehaviour, contract = LightWithIds_Methods, marker = UnityObject {
        fields {
            pub _lightManager: __il::Gc<crate::GlobalNamespace::LightWithIdManager>,
            pub _lightWithIds: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::LightWithIds_LightWithId>>>,
            pub _isRegistered: bool,
            pub _childrenColorWasSet: bool,
        }
        types {
            #[cfg(feature = "LightWithIds+LightWithId")]
            pub LightWithId = crate::GlobalNamespace::LightWithIds_LightWithId;
        }
        methods {
            virtual(4) fn Awake();
            abstract(6) fn GetLightWithIds() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::LightWithIds_LightWithId>>>;
            inst fn HandleLightManagerDidChangeSomeColorsThisFrame();
            inst fn MarkChildrenColorAsSet();
            ctor fn New();
            inst fn OnDisable();
            virtual(5) fn OnEnable();
            abstract(7) fn ProcessNewColorData();
            inst fn RegisterForColorChanges();
            inst fn SetNewLightsWithIds(lightsWithIds: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::LightWithIds_LightWithId>>>);
            inst fn Start();
            inst fn UnregisterFromColorChanges();
            inst fn _ctor() = ".ctor";
            inst fn get_lightWithIds() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::LightWithIds_LightWithId>>>;
        }
    }
}
#[cfg(feature = "cordl_class_LightWithIds+LightWithId")]
cordl_type! {
    #[il2cpp("", "LightWithIds/LightWithId", feature = "LightWithIds+LightWithId")]
    class LightWithIds_LightWithId: __il::Il2CppObject, contract = LightWithIds_LightWithId_Methods {
        implements {
            crate::GlobalNamespace::ILightWithId,
        }
        fields {
            pub _lightId: i32,
            pub _usesCompositeId: bool,
            pub _groupId: i32,
            pub _elementId: i32,
            pub _color: crate::UnityEngine::Color,
            pub _isRegistered: bool,
            pub _parentLightWithIds: __il::Gc<crate::GlobalNamespace::LightWithIds>,
        }
        methods {
            virtual(11) fn ColorWasSet(newColor: crate::UnityEngine::Color);
            ctor fn New_0();
            ctor fn New_i32_1(lightId: i32);
            ctor fn New_i32_i32_i32_2(lightId: i32, groupId: i32, elementId: i32);
            inst fn __SetIsRegistered();
            inst fn __SetIsUnRegistered();
            inst fn __SetParentLightWithIds(parentLightWithIds: __il::Gc<crate::GlobalNamespace::LightWithIds>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(lightId: i32) = ".ctor";
            inst fn _ctor_i32_i32_i32_2(lightId: i32, groupId: i32, elementId: i32) = ".ctor";
            inst fn get_color() -> crate::UnityEngine::Color;
            inst fn get_elementId() -> i32;
            inst fn get_groupId() -> i32;
            inst fn get_isRegistered() -> bool;
            inst fn get_lightId() -> i32;
        }
    }
}
