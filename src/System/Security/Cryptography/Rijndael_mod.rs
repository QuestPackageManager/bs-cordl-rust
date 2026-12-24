use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+Rijndael")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "Rijndael", feature = "System+Security+Cryptography+Rijndael")]
    class Rijndael: crate::System::Security::Cryptography::SymmetricAlgorithm, contract = Rijndael_Methods {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
