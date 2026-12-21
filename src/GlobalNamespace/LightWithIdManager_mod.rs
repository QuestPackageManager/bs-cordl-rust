use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightWithIdManager")]
cordl_type! {
    #[il2cpp("", "LightWithIdManager", feature = "LightWithIdManager")]
    class LightWithIdManager: crate::UnityEngine::MonoBehaviour {
        fields {
            pub didChangeSomeColorsThisFrameEvent: __il::Gc<crate::System::Action>,
            pub _lights: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::ILightWithId>>>>>,
            pub _colors: __il::Gc<__il::Il2CppArray<crate::System::Nullable_1<crate::UnityEngine::Color>>>,
            pub _lightsToUnregister: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::ILightWithId>>>,
            pub _didChangeSomeColorsThisFrame: bool,
        }
        consts {
            kMaxLightId: i32 = 550i32;
        }
        methods {
            inst fn GetColorForId(lightId: i32, initializeIfNull: bool) -> crate::UnityEngine::Color;
            inst fn LateUpdate();
            ctor fn New();
            inst fn RegisterLight(lightWithId: __il::Gc<crate::GlobalNamespace::ILightWithId>);
            inst fn SetColorForId(lightId: i32, color: crate::UnityEngine::Color);
            inst fn UnregisterLight(lightWithId: __il::Gc<crate::GlobalNamespace::ILightWithId>);
            inst fn _ctor() = ".ctor";
            inst fn add_didChangeSomeColorsThisFrameEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_didChangeSomeColorsThisFrameEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
