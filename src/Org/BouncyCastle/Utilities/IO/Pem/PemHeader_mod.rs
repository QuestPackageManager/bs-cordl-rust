use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+IO+Pem+PemHeader")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.IO.Pem", "PemHeader", feature = "Org+BouncyCastle+Utilities+IO+Pem+PemHeader")]
    class PemHeader: __il::Il2CppObject {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub val: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode_0() -> i32 = "GetHashCode";
            inst fn GetHashCode_Il2CppString1(s: __il::Gc<__il::Il2CppString>) -> i32 = "GetHashCode";
            ctor fn New(name: __il::Gc<__il::Il2CppString>, val: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, val: __il::Gc<__il::Il2CppString>) = ".ctor";
            virtual(4) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn get_Value() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
