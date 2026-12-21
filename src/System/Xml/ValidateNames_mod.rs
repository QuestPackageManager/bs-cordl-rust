use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+ValidateNames")]
cordl_type! {
    #[il2cpp("System.Xml", "ValidateNames", feature = "System+Xml+ValidateNames")]
    class ValidateNames: __il::Il2CppObject {
        methods {
            static fn GetInvalidNameException(s: __il::Gc<__il::Il2CppString>, offsetStartChar: i32, offsetBadChar: i32) -> __il::Gc<crate::System::Exception>;
            static fn IsNameNoNamespaces(s: __il::Gc<__il::Il2CppString>) -> bool;
            static fn ParseNCName_Il2CppString1(s: __il::Gc<__il::Il2CppString>) -> i32 = "ParseNCName";
            static fn ParseNCName_i32_0(s: __il::Gc<__il::Il2CppString>, offset: i32) -> i32 = "ParseNCName";
            static fn ParseNameNoNamespaces(s: __il::Gc<__il::Il2CppString>, offset: i32) -> i32;
            static fn ParseNmtoken(s: __il::Gc<__il::Il2CppString>, offset: i32) -> i32;
            static fn ParseNmtokenNoNamespaces(s: __il::Gc<__il::Il2CppString>, offset: i32) -> i32;
            static fn ParseQName(s: __il::Gc<__il::Il2CppString>, offset: i32, colonOffset: __il::ByRefMut<i32>) -> i32;
            static fn ParseQNameThrow(s: __il::Gc<__il::Il2CppString>, prefix: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, localName: __il::ByRefMut<__il::Gc<__il::Il2CppString>>);
            static fn SplitQName(name: __il::Gc<__il::Il2CppString>, prefix: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, lname: __il::ByRefMut<__il::Gc<__il::Il2CppString>>);
            static fn ThrowInvalidName(s: __il::Gc<__il::Il2CppString>, offsetStartChar: i32, offsetBadChar: i32);
        }
    }
}
