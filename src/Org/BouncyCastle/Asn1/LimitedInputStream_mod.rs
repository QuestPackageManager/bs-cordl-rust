use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+LimitedInputStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "LimitedInputStream", feature = "Org+BouncyCastle+Asn1+LimitedInputStream")]
    class LimitedInputStream: crate::Org::BouncyCastle::Utilities::IO::BaseInputStream, contract = LimitedInputStream_Methods {
        fields {
            pub _in: __il::Gc<crate::System::IO::Stream>,
            pub _limit: i32,
        }
        methods {
            ctor fn New(inStream: __il::Gc<crate::System::IO::Stream>, limit: i32);
            virtual(43) fn SetParentEofDetect(on: bool);
            inst fn _ctor(inStream: __il::Gc<crate::System::IO::Stream>, limit: i32) = ".ctor";
            virtual(42) fn get_Limit() -> i32;
        }
    }
}
