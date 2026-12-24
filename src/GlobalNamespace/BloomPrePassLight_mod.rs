use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomPrePassLight")]
cordl_type! {
    #[il2cpp("", "BloomPrePassLight", feature = "BloomPrePassLight")]
    class BloomPrePassLight: crate::UnityEngine::MonoBehaviour, contract = BloomPrePassLight_Methods, marker = UnityObject {
        fields {
            pub _lightType: __il::Gc<crate::GlobalNamespace::BloomPrePassLightTypeSO>,
            pub _registeredWithLightType: __il::Gc<crate::GlobalNamespace::BloomPrePassLightTypeSO>,
            pub _isRegistered: bool,
            pub _isBeingDestroyed: bool,
        }
        types {
            #[cfg(feature = "BloomPrePassLight+LightsDataItem")]
            pub LightsDataItem = crate::GlobalNamespace::BloomPrePassLight_LightsDataItem;
        }
        methods {
            abstract(6) fn DidRegisterLight();
            abstract(7) fn FillInputData(lightNum: __il::ByRefMut<i32>, data: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::BloomPrePassRendererSO_InputData>>);
            ctor fn New();
            inst fn OnDestroy();
            virtual(5) fn OnDisable();
            virtual(4) fn OnEnable();
            abstract(8) fn Refresh();
            inst fn RegisterLight();
            inst fn UnregisterLight();
            inst fn _ctor() = ".ctor";
            static fn get_bloomLightsDict() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::GlobalNamespace::BloomPrePassLightTypeSO>, __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::GlobalNamespace::BloomPrePassLight>>>>>;
            static fn get_lightsDataItems() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::BloomPrePassLight_LightsDataItem>>>;
        }
    }
}
#[cfg(feature = "cordl_class_BloomPrePassLight+LightsDataItem")]
cordl_type! {
    #[il2cpp("", "BloomPrePassLight/LightsDataItem", feature = "BloomPrePassLight+LightsDataItem")]
    class BloomPrePassLight_LightsDataItem: __il::Il2CppObject {
        fields {
            pub lightType: __il::Gc<crate::GlobalNamespace::BloomPrePassLightTypeSO>,
            pub lights: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::GlobalNamespace::BloomPrePassLight>>>,
        }
        methods {
            ctor fn New(lightType: __il::Gc<crate::GlobalNamespace::BloomPrePassLightTypeSO>, lights: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::GlobalNamespace::BloomPrePassLight>>>);
            inst fn _ctor(lightType: __il::Gc<crate::GlobalNamespace::BloomPrePassLightTypeSO>, lights: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::GlobalNamespace::BloomPrePassLight>>>) = ".ctor";
        }
    }
}
