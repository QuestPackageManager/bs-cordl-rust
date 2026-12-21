use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SelectSubMenuDestination")]
cordl_type! {
    #[il2cpp("", "SelectSubMenuDestination", feature = "SelectSubMenuDestination")]
    class SelectSubMenuDestination: crate::GlobalNamespace::MenuDestination {
        fields {
            pub menuDestination: crate::GlobalNamespace::SelectSubMenuDestination_Destination,
        }
        types {
            #[cfg(feature = "SelectSubMenuDestination+Destination")]
            pub Destination = crate::GlobalNamespace::SelectSubMenuDestination_Destination;
        }
        methods {
            ctor fn New(menuDestination: crate::GlobalNamespace::SelectSubMenuDestination_Destination);
            inst fn _ctor(menuDestination: crate::GlobalNamespace::SelectSubMenuDestination_Destination) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_SelectSubMenuDestination+Destination")]
cordl_type! {
    #[il2cpp("", "SelectSubMenuDestination/Destination")]
    enum SelectSubMenuDestination_Destination: i32 {
        Campaign = 1i32,
        MainMenu = 0i32,
        Multiplayer = 6i32,
        PartyFreePlay = 3i32,
        Settings = 4i32,
        SoloFreePlay = 2i32,
        Tutorial = 5i32,
    }
}
