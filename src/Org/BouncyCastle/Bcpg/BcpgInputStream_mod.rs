use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+BcpgInputStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "BcpgInputStream", feature = "Org+BouncyCastle+Bcpg+BcpgInputStream")]
    class BcpgInputStream: crate::Org::BouncyCastle::Utilities::IO::BaseInputStream {
        fields {
            pub m_in: __il::Gc<crate::System::IO::Stream>,
            pub next: bool,
            pub nextB: i32,
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Bcpg+BcpgInputStream+PartialInputStream")]
            pub PartialInputStream = crate::Org::BouncyCastle::Bcpg::BcpgInputStream_PartialInputStream;
        }
        methods {
            virtual(21) fn Close();
            ctor fn New(inputStream: __il::Gc<crate::System::IO::Stream>);
            inst fn NextPacketTag() -> crate::Org::BouncyCastle::Bcpg::PacketTag;
            virtual(35) fn Read(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            inst fn ReadAll() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(37) fn ReadByte() -> i32;
            inst fn ReadFully_Il2CppArray1(buffer: __il::Gc<__il::Il2CppArray<u8>>) = "ReadFully";
            inst fn ReadFully_i32_i32_0(buffer: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32) = "ReadFully";
            inst fn ReadPacket() -> __il::Gc<crate::Org::BouncyCastle::Bcpg::Packet>;
            static fn Wrap(inStr: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>;
            inst fn _ctor(inputStream: __il::Gc<crate::System::IO::Stream>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+BcpgInputStream+PartialInputStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "BcpgInputStream/PartialInputStream", feature = "Org+BouncyCastle+Bcpg+BcpgInputStream+PartialInputStream")]
    class BcpgInputStream_PartialInputStream: crate::Org::BouncyCastle::Utilities::IO::BaseInputStream {
        fields {
            pub m_in: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>,
            pub partial: bool,
            pub dataLength: i32,
        }
        methods {
            ctor fn New(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>, partial: bool, dataLength: i32);
            virtual(35) fn Read(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            virtual(37) fn ReadByte() -> i32;
            inst fn ReadPartialDataLength() -> i32;
            inst fn _ctor(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>, partial: bool, dataLength: i32) = ".ctor";
        }
    }
}
