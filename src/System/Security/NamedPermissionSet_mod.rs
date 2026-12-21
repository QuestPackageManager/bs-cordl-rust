use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+NamedPermissionSet")]
cordl_type! {
    #[il2cpp("System.Security", "NamedPermissionSet", feature = "System+Security+NamedPermissionSet")]
    class NamedPermissionSet: crate::System::Security::PermissionSet {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub description: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_0();
            ctor fn New_Il2CppString2(name: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_PermissionState1(name: __il::Gc<__il::Il2CppString>, state: crate::System::Security::Permissions::PermissionState);
            virtual(13) fn ToXml() -> __il::Gc<crate::System::Security::SecurityElement>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString2(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_PermissionState1(name: __il::Gc<__il::Il2CppString>, state: crate::System::Security::Permissions::PermissionState) = ".ctor";
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Name(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
