use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CreateServerFormController")]
cordl_type! {
    #[il2cpp("", "CreateServerFormController", feature = "CreateServerFormController")]
    class CreateServerFormController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _maxPlayersList: __il::Gc<crate::GlobalNamespace::FormattedFloatListSettingsController>,
            pub _netDiscoverable: bool,
        }
        consts {
            kMaxPlayers: i32 = 5i32;
            kMinPlayers: i32 = 2i32;
        }
        methods {
            ctor fn New();
            inst fn Setup(selectedNumberOfPlayers: i32, netDiscoverable: bool);
            inst fn _ctor() = ".ctor";
            inst fn get_formData() -> crate::GlobalNamespace::CreateServerFormData;
        }
    }
}
