use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+IO+PushbackStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.IO", "PushbackStream", feature = "Org+BouncyCastle+Utilities+IO+PushbackStream")]
    class PushbackStream: crate::Org::BouncyCastle::Utilities::IO::FilterStream {
        fields {
            pub buf: i32,
        }
        methods {
            ctor fn New(s: __il::Gc<crate::System::IO::Stream>);
            virtual(35) fn Read(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            virtual(37) fn ReadByte() -> i32;
            virtual(42) fn Unread(b: i32);
            inst fn _ctor(s: __il::Gc<crate::System::IO::Stream>) = ".ctor";
        }
    }
}
