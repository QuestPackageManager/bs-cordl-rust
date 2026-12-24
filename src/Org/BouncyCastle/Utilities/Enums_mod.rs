use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Enums")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities", "Enums", feature = "Org+BouncyCastle+Utilities+Enums")]
    class Enums: __il::Il2CppObject, contract = Enums_Methods {
        methods {
            static fn GetArbitraryValue(enumType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Enum>;
            static fn GetEnumValue(enumType: __il::Gc<crate::System::Type>, s: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Enum>;
            static fn GetEnumValues(enumType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Array>;
            static fn IsEnumType(t: __il::Gc<crate::System::Type>) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
