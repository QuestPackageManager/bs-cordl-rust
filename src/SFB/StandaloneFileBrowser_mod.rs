use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SFB+StandaloneFileBrowser")]
cordl_type! {
    #[il2cpp("SFB", "StandaloneFileBrowser", feature = "SFB+StandaloneFileBrowser")]
    class StandaloneFileBrowser: __il::Il2CppObject {
        methods {
            ctor fn New();
            static fn OpenFilePanelAsync_Il2CppArray1(title: __il::Gc<__il::Il2CppString>, directory: __il::Gc<__il::Il2CppString>, extensions: __il::Gc<__il::Il2CppArray<crate::SFB::ExtensionFilter>>, multiselect: bool, cb: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>>>) = "OpenFilePanelAsync";
            static fn OpenFilePanelAsync_Il2CppString0(title: __il::Gc<__il::Il2CppString>, directory: __il::Gc<__il::Il2CppString>, extension: __il::Gc<__il::Il2CppString>, multiselect: bool, cb: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>>>) = "OpenFilePanelAsync";
            static fn OpenFilePanel_Il2CppArray1(title: __il::Gc<__il::Il2CppString>, directory: __il::Gc<__il::Il2CppString>, extensions: __il::Gc<__il::Il2CppArray<crate::SFB::ExtensionFilter>>, multiselect: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>> = "OpenFilePanel";
            static fn OpenFilePanel_Il2CppString0(title: __il::Gc<__il::Il2CppString>, directory: __il::Gc<__il::Il2CppString>, extension: __il::Gc<__il::Il2CppString>, multiselect: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>> = "OpenFilePanel";
            static fn OpenFolderPanel(title: __il::Gc<__il::Il2CppString>, directory: __il::Gc<__il::Il2CppString>, multiselect: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn OpenFolderPanelAsync(title: __il::Gc<__il::Il2CppString>, directory: __il::Gc<__il::Il2CppString>, multiselect: bool, cb: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>>>);
            static fn SaveFilePanelAsync_Il2CppArray1(title: __il::Gc<__il::Il2CppString>, directory: __il::Gc<__il::Il2CppString>, defaultName: __il::Gc<__il::Il2CppString>, extensions: __il::Gc<__il::Il2CppArray<crate::SFB::ExtensionFilter>>, cb: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>) = "SaveFilePanelAsync";
            static fn SaveFilePanelAsync_Il2CppString0(title: __il::Gc<__il::Il2CppString>, directory: __il::Gc<__il::Il2CppString>, defaultName: __il::Gc<__il::Il2CppString>, extension: __il::Gc<__il::Il2CppString>, cb: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>) = "SaveFilePanelAsync";
            static fn SaveFilePanel_Il2CppArray1(title: __il::Gc<__il::Il2CppString>, directory: __il::Gc<__il::Il2CppString>, defaultName: __il::Gc<__il::Il2CppString>, extensions: __il::Gc<__il::Il2CppArray<crate::SFB::ExtensionFilter>>) -> __il::Gc<__il::Il2CppString> = "SaveFilePanel";
            static fn SaveFilePanel_Il2CppString0(title: __il::Gc<__il::Il2CppString>, directory: __il::Gc<__il::Il2CppString>, defaultName: __il::Gc<__il::Il2CppString>, extension: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "SaveFilePanel";
            inst fn _ctor() = ".ctor";
        }
    }
}
