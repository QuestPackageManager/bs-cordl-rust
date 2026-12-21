use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Tayx+Graphy+Utils+G_ExtensionMethods")]
cordl_type! {
    #[il2cpp("Tayx.Graphy.Utils", "G_ExtensionMethods", feature = "Tayx+Graphy+Utils+G_ExtensionMethods")]
    class G_ExtensionMethods: __il::Il2CppObject {
        methods {
            static fn SetAllActive_List_1__cordl_bool0(gameObjects: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::GameObject>>>, active: bool) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::GameObject>>> = "SetAllActive";
            static fn SetAllActive_List_1__cordl_bool1(images: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UI::Image>>>, active: bool) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UI::Image>>> = "SetAllActive";
            static fn SetOneActive(images: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UI::Image>>>, active: i32) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UI::Image>>>;
        }
    }
}
