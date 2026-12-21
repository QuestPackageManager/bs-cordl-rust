use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CreditsData")]
cordl_type! {
    #[il2cpp("", "CreditsData", feature = "CreditsData")]
    class CreditsData: __il::Il2CppObject {
        fields {
            pub creditsItems: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::CreditsData_RootCreditsItem>>>,
        }
        types {
            #[cfg(feature = "CreditsData+ChildCreditsItem")]
            pub ChildCreditsItem = crate::GlobalNamespace::CreditsData_ChildCreditsItem;
            #[cfg(feature = "CreditsData+RootCreditsItem")]
            pub RootCreditsItem = crate::GlobalNamespace::CreditsData_RootCreditsItem;
            #[cfg(feature = "CreditsData+Text")]
            pub Text = crate::GlobalNamespace::CreditsData_Text;
            #[cfg(feature = "CreditsData+TextStyle")]
            pub TextStyle = crate::GlobalNamespace::CreditsData_TextStyle;
        }
        methods {
            static fn Deserialize(text: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::CreditsData>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_CreditsData+ChildCreditsItem")]
cordl_type! {
    #[il2cpp("", "CreditsData/ChildCreditsItem", feature = "CreditsData+ChildCreditsItem")]
    class CreditsData_ChildCreditsItem: __il::Il2CppObject {
        fields {
            pub title: __il::Gc<crate::GlobalNamespace::CreditsData_Text>,
            pub text: __il::Gc<crate::GlobalNamespace::CreditsData_Text>,
        }
        methods {
            inst fn HasText() -> bool;
            inst fn HasTitle() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_CreditsData+RootCreditsItem")]
cordl_type! {
    #[il2cpp("", "CreditsData/RootCreditsItem", feature = "CreditsData+RootCreditsItem")]
    class CreditsData_RootCreditsItem: __il::Il2CppObject {
        fields {
            pub title: __il::Gc<crate::GlobalNamespace::CreditsData_Text>,
            pub text: __il::Gc<crate::GlobalNamespace::CreditsData_Text>,
            pub rowCountOverride: i32,
            pub creditsItems: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::CreditsData_ChildCreditsItem>>>,
        }
        methods {
            inst fn HasRowItems() -> bool;
            inst fn HasText() -> bool;
            inst fn HasTitle() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_CreditsData+Text")]
cordl_type! {
    #[il2cpp("", "CreditsData/Text", feature = "CreditsData+Text")]
    class CreditsData_Text: __il::Il2CppObject {
        fields {
            pub text: __il::Gc<__il::Il2CppString>,
            pub localized: bool,
            pub style: crate::GlobalNamespace::CreditsData_TextStyle,
        }
        methods {
            inst fn IsEmpty() -> bool;
            ctor fn New();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_CreditsData+TextStyle")]
cordl_type! {
    #[il2cpp("", "CreditsData/TextStyle")]
    enum CreditsData_TextStyle: i32 {
        Header = 2i32,
        Normal = 0i32,
        Title = 1i32,
    }
}
