use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Asn1Generator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "Asn1Generator", feature = "Org+BouncyCastle+Asn1+Asn1Generator")]
    class Asn1Generator: __il::Il2CppObject {
        fields {
            pub _out: __il::Gc<crate::System::IO::Stream>,
        }
        methods {
            virtual(4) fn AddObject(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            virtual(6) fn Close();
            virtual(5) fn GetRawOutputStream() -> __il::Gc<crate::System::IO::Stream>;
            ctor fn New(outStream: __il::Gc<crate::System::IO::Stream>);
            inst fn _ctor(outStream: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn get_Out() -> __il::Gc<crate::System::IO::Stream>;
        }
    }
}
