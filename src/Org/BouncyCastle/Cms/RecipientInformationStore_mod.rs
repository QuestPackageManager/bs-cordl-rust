use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+RecipientInformationStore")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "RecipientInformationStore", feature = "Org+BouncyCastle+Cms+RecipientInformationStore")]
    class RecipientInformationStore: __il::Il2CppObject {
        fields {
            pub all: __il::Gc<crate::System::Collections::IList>,
            pub table: __il::Gc<crate::System::Collections::IDictionary>,
        }
        methods {
            inst fn GetFirstRecipient(selector: __il::Gc<crate::Org::BouncyCastle::Cms::RecipientID>) -> __il::Gc<crate::Org::BouncyCastle::Cms::RecipientInformation>;
            inst fn GetRecipients_0() -> __il::Gc<crate::System::Collections::ICollection> = "GetRecipients";
            inst fn GetRecipients_RecipientID1(selector: __il::Gc<crate::Org::BouncyCastle::Cms::RecipientID>) -> __il::Gc<crate::System::Collections::ICollection> = "GetRecipients";
            ctor fn New(recipientInfos: __il::Gc<crate::System::Collections::ICollection>);
            inst fn _ctor(recipientInfos: __il::Gc<crate::System::Collections::ICollection>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_Item(selector: __il::Gc<crate::Org::BouncyCastle::Cms::RecipientID>) -> __il::Gc<crate::Org::BouncyCastle::Cms::RecipientInformation>;
        }
    }
}
