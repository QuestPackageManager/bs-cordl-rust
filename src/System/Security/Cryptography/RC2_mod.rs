use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+RC2")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "RC2", feature = "System+Security+Cryptography+RC2")]
    class RC2: crate::System::Security::Cryptography::SymmetricAlgorithm, fields_at = 0x44, contract = RC2_Methods {
        fields {
            pub EffectiveKeySizeValue: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(26) fn get_EffectiveKeySize() -> i32;
            virtual(14) fn get_KeySize() -> i32;
            virtual(15) fn set_KeySize(value: i32);
        }
    }
}
