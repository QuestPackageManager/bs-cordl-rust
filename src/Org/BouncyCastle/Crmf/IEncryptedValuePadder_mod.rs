use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crmf+IEncryptedValuePadder")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crmf", "IEncryptedValuePadder", feature = "Org+BouncyCastle+Crmf+IEncryptedValuePadder")]
    interface IEncryptedValuePadder, contract = IEncryptedValuePadder_Methods {
        methods {
            virtual(0) fn GetPaddedData(data: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(1) fn GetUnpaddedData(paddedData: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
