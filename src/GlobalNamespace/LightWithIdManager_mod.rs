use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightWithIdManager")]
cordl_type! {
    #[il2cpp("", "LightWithIdManager", feature = "LightWithIdManager")]
    class LightWithIdManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub didChangeSomeColorsThisFrameEvent: __il::Gc<crate::System::Action>,
            pub _lightGroups: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::LightGroup>>>,
            pub _oldMapping: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::LightWithIdManager_LightMapData>>>,
            pub _newMapping: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::LightWithIdManager_LightMapData>>>>>,
            pub _didChangeSomeColorsThisFrame: bool,
        }
        consts {
            kMaxLightId: i32 = 550i32;
        }
        types {
            #[cfg(feature = "LightWithIdManager+LightMapData")]
            pub LightMapData = crate::GlobalNamespace::LightWithIdManager_LightMapData;
        }
        methods {
            inst fn GetColorForId_LightWithIdManager_LightMapData_ByRefMut2(lightMapData: __il::Gc<crate::GlobalNamespace::LightWithIdManager_LightMapData>, color: __il::ByRefMut<crate::UnityEngine::Color>) -> bool = "GetColorForId";
            inst fn GetColorForId_i32__cordl_bool0(lightId: i32, initializeIfNull: bool) -> crate::UnityEngine::Color = "GetColorForId";
            inst fn GetColorForId_i32_i32__cordl_bool1(groupId: i32, elementId: i32, initializeIfNull: bool) -> crate::UnityEngine::Color = "GetColorForId";
            inst fn LateUpdate();
            ctor fn New();
            inst fn OnEnable();
            inst fn RegisterLight(lightWithId: __il::Gc<crate::GlobalNamespace::ILightWithId>);
            inst fn SetColorForId_LightWithIdManager_LightMapData_Color2(lightMapData: __il::Gc<crate::GlobalNamespace::LightWithIdManager_LightMapData>, color: crate::UnityEngine::Color) = "SetColorForId";
            inst fn SetColorForId_i32_Color0(lightId: i32, color: crate::UnityEngine::Color) = "SetColorForId";
            inst fn SetColorForId_i32_i32_Color1(groupId: i32, elementId: i32, color: crate::UnityEngine::Color) = "SetColorForId";
            inst fn UnregisterLight(lightWithId: __il::Gc<crate::GlobalNamespace::ILightWithId>);
            inst fn _ctor() = ".ctor";
            inst fn add_didChangeSomeColorsThisFrameEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_didChangeSomeColorsThisFrameEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
#[cfg(feature = "cordl_class_LightWithIdManager+LightMapData")]
cordl_type! {
    #[il2cpp("", "LightWithIdManager/LightMapData", feature = "LightWithIdManager+LightMapData")]
    class LightWithIdManager_LightMapData: __il::Il2CppObject {
        fields {
            pub lightInstances: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::ILightWithId>>>,
            pub color: crate::UnityEngine::Color,
            pub hasColor: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
