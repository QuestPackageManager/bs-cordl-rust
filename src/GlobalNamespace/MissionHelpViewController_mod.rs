use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionHelpViewController")]
cordl_type! {
    #[il2cpp("", "MissionHelpViewController", feature = "MissionHelpViewController")]
    class MissionHelpViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _okButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _missionHelpGameObjectPairs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MissionHelpViewController_MissionHelpGameObjectPair>>>,
            pub didFinishEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MissionHelpViewController>>>,
            pub _missionHelp: __il::Gc<crate::GlobalNamespace::MissionHelpSO>,
        }
        types {
            #[cfg(feature = "MissionHelpViewController+MissionHelpGameObjectPair")]
            pub MissionHelpGameObjectPair = crate::GlobalNamespace::MissionHelpViewController_MissionHelpGameObjectPair;
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            ctor fn New();
            inst fn OkButtonPressed();
            inst fn RefreshContent();
            inst fn Setup(missionHelp: __il::Gc<crate::GlobalNamespace::MissionHelpSO>);
            inst fn _ctor() = ".ctor";
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MissionHelpViewController>>>);
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MissionHelpViewController>>>);
        }
    }
}
#[cfg(feature = "cordl_class_MissionHelpViewController+MissionHelpGameObjectPair")]
cordl_type! {
    #[il2cpp("", "MissionHelpViewController/MissionHelpGameObjectPair", feature = "MissionHelpViewController+MissionHelpGameObjectPair")]
    class MissionHelpViewController_MissionHelpGameObjectPair: __il::Il2CppObject {
        fields {
            pub missionHelp: __il::Gc<crate::GlobalNamespace::MissionHelpSO>,
            pub gameObject: __il::Gc<crate::UnityEngine::GameObject>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
