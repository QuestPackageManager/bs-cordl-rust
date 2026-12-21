use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FileBrowserItem")]
cordl_type! {
    #[il2cpp("", "FileBrowserItem", feature = "FileBrowserItem")]
    class FileBrowserItem: __il::Il2CppObject {
        fields {
            pub _displayName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _fullPath_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _isDirectory_k__BackingField: bool,
        }
        methods {
            ctor fn New(displayName: __il::Gc<__il::Il2CppString>, fullPath: __il::Gc<__il::Il2CppString>, isDirectory: bool);
            inst fn _ctor(displayName: __il::Gc<__il::Il2CppString>, fullPath: __il::Gc<__il::Il2CppString>, isDirectory: bool) = ".ctor";
            inst fn get_displayName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_fullPath() -> __il::Gc<__il::Il2CppString>;
            inst fn get_isDirectory() -> bool;
            inst fn set_displayName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_fullPath(value: __il::Gc<__il::Il2CppString>);
            inst fn set_isDirectory(value: bool);
        }
    }
}
