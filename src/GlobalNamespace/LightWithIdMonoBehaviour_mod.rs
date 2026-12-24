use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightWithIdMonoBehaviour")]
cordl_type! {
    #[il2cpp("", "LightWithIdMonoBehaviour", feature = "LightWithIdMonoBehaviour")]
    class LightWithIdMonoBehaviour: crate::UnityEngine::MonoBehaviour, contract = LightWithIdMonoBehaviour_Methods, marker = UnityObject {
        implements {
            crate::GlobalNamespace::ILightWithId,
        }
        fields {
            pub _ID: i32,
            pub _groupId: i32,
            pub _elementId: i32,
            pub _lightManager: __il::Gc<crate::GlobalNamespace::LightWithIdManager>,
            pub _isRegistered: bool,
        }
        methods {
            abstract(11) fn ColorWasSet(color: crate::UnityEngine::Color);
            ctor fn New();
            virtual(14) fn OnDisable();
            virtual(12) fn OnEnable();
            inst fn RegisterLight();
            inst fn SetLightId(newLightId: i32);
            virtual(13) fn Start();
            inst fn __SetIsRegistered();
            inst fn __SetIsUnRegistered();
            inst fn _ctor() = ".ctor";
            inst fn get_elementId() -> i32;
            inst fn get_groupId() -> i32;
            inst fn get_isRegistered() -> bool;
            inst fn get_lightId() -> i32;
        }
    }
}
