use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SFB+IStandaloneFileBrowser")]
cordl_type! {
    #[il2cpp("SFB", "IStandaloneFileBrowser", feature = "SFB+IStandaloneFileBrowser")]
    interface IStandaloneFileBrowser {
        methods {
            virtual(0) fn OpenFilePanel(title: __il::Gc<__il::Il2CppString>, directory: __il::Gc<__il::Il2CppString>, extensions: __il::Gc<__il::Il2CppArray<crate::SFB::ExtensionFilter>>, multiselect: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            virtual(3) fn OpenFilePanelAsync(title: __il::Gc<__il::Il2CppString>, directory: __il::Gc<__il::Il2CppString>, extensions: __il::Gc<__il::Il2CppArray<crate::SFB::ExtensionFilter>>, multiselect: bool, cb: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>>>);
            virtual(1) fn OpenFolderPanel(title: __il::Gc<__il::Il2CppString>, directory: __il::Gc<__il::Il2CppString>, multiselect: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            virtual(4) fn OpenFolderPanelAsync(title: __il::Gc<__il::Il2CppString>, directory: __il::Gc<__il::Il2CppString>, multiselect: bool, cb: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>>>);
            virtual(2) fn SaveFilePanel(title: __il::Gc<__il::Il2CppString>, directory: __il::Gc<__il::Il2CppString>, defaultName: __il::Gc<__il::Il2CppString>, extensions: __il::Gc<__il::Il2CppArray<crate::SFB::ExtensionFilter>>) -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn SaveFilePanelAsync(title: __il::Gc<__il::Il2CppString>, directory: __il::Gc<__il::Il2CppString>, defaultName: __il::Gc<__il::Il2CppString>, extensions: __il::Gc<__il::Il2CppArray<crate::SFB::ExtensionFilter>>, cb: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
        }
    }
}
