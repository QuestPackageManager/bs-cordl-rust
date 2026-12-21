use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+SignerInformationStore")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "SignerInformationStore", feature = "Org+BouncyCastle+Cms+SignerInformationStore")]
    class SignerInformationStore: __il::Il2CppObject {
        fields {
            pub all: __il::Gc<crate::System::Collections::IList>,
            pub table: __il::Gc<crate::System::Collections::IDictionary>,
        }
        methods {
            inst fn GetFirstSigner(selector: __il::Gc<crate::Org::BouncyCastle::Cms::SignerID>) -> __il::Gc<crate::Org::BouncyCastle::Cms::SignerInformation>;
            inst fn GetSigners_0() -> __il::Gc<crate::System::Collections::ICollection> = "GetSigners";
            inst fn GetSigners_SignerID1(selector: __il::Gc<crate::Org::BouncyCastle::Cms::SignerID>) -> __il::Gc<crate::System::Collections::ICollection> = "GetSigners";
            ctor fn New_ICollection1(signerInfos: __il::Gc<crate::System::Collections::ICollection>);
            ctor fn New_SignerInformation0(signerInfo: __il::Gc<crate::Org::BouncyCastle::Cms::SignerInformation>);
            inst fn _ctor_ICollection1(signerInfos: __il::Gc<crate::System::Collections::ICollection>) = ".ctor";
            inst fn _ctor_SignerInformation0(signerInfo: __il::Gc<crate::Org::BouncyCastle::Cms::SignerInformation>) = ".ctor";
            inst fn get_Count() -> i32;
        }
    }
}
