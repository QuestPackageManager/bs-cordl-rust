use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+DtlsReassembler")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "DtlsReassembler", feature = "Org+BouncyCastle+Crypto+Tls+DtlsReassembler")]
    class DtlsReassembler: __il::Il2CppObject {
        fields {
            pub mMsgType: u8,
            pub mBody: __il::Gc<__il::Il2CppArray<u8>>,
            pub mMissing: __il::Gc<crate::System::Collections::IList>,
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Crypto+Tls+DtlsReassembler+Range")]
            pub Range = crate::Org::BouncyCastle::Crypto::Tls::DtlsReassembler_Range;
        }
        methods {
            inst fn ContributeFragment(msg_type: u8, length: i32, buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, fragment_offset: i32, fragment_length: i32);
            inst fn GetBodyIfComplete() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New(msg_type: u8, length: i32);
            inst fn Reset();
            inst fn _ctor(msg_type: u8, length: i32) = ".ctor";
            inst fn get_MsgType() -> u8;
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+DtlsReassembler+Range")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "DtlsReassembler/Range", feature = "Org+BouncyCastle+Crypto+Tls+DtlsReassembler+Range")]
    class DtlsReassembler_Range: __il::Il2CppObject {
        fields {
            pub mStart: i32,
            pub mEnd: i32,
        }
        methods {
            ctor fn New(start: i32, end: i32);
            inst fn _ctor(start: i32, end: i32) = ".ctor";
            inst fn get_End() -> i32;
            inst fn get_Start() -> i32;
            inst fn set_End(value: i32);
            inst fn set_Start(value: i32);
        }
    }
}
