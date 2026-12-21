use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+IO+TeeInputStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.IO", "TeeInputStream", feature = "Org+BouncyCastle+Utilities+IO+TeeInputStream")]
    class TeeInputStream: crate::Org::BouncyCastle::Utilities::IO::BaseInputStream {
        fields {
            pub input: __il::Gc<crate::System::IO::Stream>,
            pub tee: __il::Gc<crate::System::IO::Stream>,
        }
        methods {
            virtual(21) fn Close();
            ctor fn New(input: __il::Gc<crate::System::IO::Stream>, tee: __il::Gc<crate::System::IO::Stream>);
            virtual(35) fn Read(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32) -> i32;
            virtual(37) fn ReadByte() -> i32;
            inst fn _ctor(input: __il::Gc<crate::System::IO::Stream>, tee: __il::Gc<crate::System::IO::Stream>) = ".ctor";
        }
    }
}
