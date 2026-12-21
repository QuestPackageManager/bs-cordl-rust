use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crmf+PKMacStreamCalculator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crmf", "PKMacStreamCalculator", feature = "Org+BouncyCastle+Crmf+PKMacStreamCalculator")]
    class PKMacStreamCalculator: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IStreamCalculator,
        }
        fields {
            pub _stream: __il::Gc<crate::Org::BouncyCastle::Crypto::IO::MacSink>,
        }
        methods {
            inst fn GetResult() -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(mac: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>);
            inst fn _ctor(mac: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>) = ".ctor";
            inst fn get_Stream() -> __il::Gc<crate::System::IO::Stream>;
        }
    }
}
