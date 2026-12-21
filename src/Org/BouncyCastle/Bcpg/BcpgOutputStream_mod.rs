use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+BcpgOutputStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "BcpgOutputStream", feature = "Org+BouncyCastle+Bcpg+BcpgOutputStream")]
    class BcpgOutputStream: crate::Org::BouncyCastle::Utilities::IO::BaseOutputStream {
        fields {
            pub outStr: __il::Gc<crate::System::IO::Stream>,
            pub partialBuffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub partialBufferLength: i32,
            pub partialPower: i32,
            pub partialOffset: i32,
        }
        consts {
            BufferSizePower: i32 = 16i32;
        }
        methods {
            virtual(21) fn Close();
            inst fn Finish();
            virtual(23) fn Flush();
            ctor fn New_PacketTag1(outStr: __il::Gc<crate::System::IO::Stream>, tag: crate::Org::BouncyCastle::Bcpg::PacketTag);
            ctor fn New_PacketTag_Il2CppArray4(outStr: __il::Gc<crate::System::IO::Stream>, tag: crate::Org::BouncyCastle::Bcpg::PacketTag, buffer: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_PacketTag_i64_3(outStr: __il::Gc<crate::System::IO::Stream>, tag: crate::Org::BouncyCastle::Bcpg::PacketTag, length: i64);
            ctor fn New_PacketTag_i64__cordl_bool2(outStr: __il::Gc<crate::System::IO::Stream>, tag: crate::Org::BouncyCastle::Bcpg::PacketTag, length: i64, oldFormat: bool);
            ctor fn New_Stream0(outStr: __il::Gc<crate::System::IO::Stream>);
            inst fn PartialFlush(isLast: bool);
            static fn Wrap(outStr: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgOutputStream>;
            virtual(38) fn Write(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            virtual(40) fn WriteByte(value: u8);
            inst fn WriteHeader(tag: crate::Org::BouncyCastle::Bcpg::PacketTag, oldPackets: bool, partial: bool, bodyLen: i64);
            virtual(44) fn WriteInt(n: i32);
            virtual(45) fn WriteLong(n: i64);
            inst fn WriteNewPacketLength(bodyLen: i64);
            inst fn WriteObject(bcpgObject: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgObject>);
            inst fn WriteObjects(v: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgObject>>>);
            inst fn WritePacket_ContainedPacket0(p: __il::Gc<crate::Org::BouncyCastle::Bcpg::ContainedPacket>) = "WritePacket";
            inst fn WritePacket_PacketTag_Il2CppArray__cordl_bool1(tag: crate::Org::BouncyCastle::Bcpg::PacketTag, body: __il::Gc<__il::Il2CppArray<u8>>, oldFormat: bool) = "WritePacket";
            inst fn WritePartial_Il2CppArray_i32_i32_1(buffer: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32) = "WritePartial";
            inst fn WritePartial_u8_0(b: u8) = "WritePartial";
            virtual(43) fn WriteShort(n: i16);
            inst fn _ctor_PacketTag1(outStr: __il::Gc<crate::System::IO::Stream>, tag: crate::Org::BouncyCastle::Bcpg::PacketTag) = ".ctor";
            inst fn _ctor_PacketTag_Il2CppArray4(outStr: __il::Gc<crate::System::IO::Stream>, tag: crate::Org::BouncyCastle::Bcpg::PacketTag, buffer: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_PacketTag_i64_3(outStr: __il::Gc<crate::System::IO::Stream>, tag: crate::Org::BouncyCastle::Bcpg::PacketTag, length: i64) = ".ctor";
            inst fn _ctor_PacketTag_i64__cordl_bool2(outStr: __il::Gc<crate::System::IO::Stream>, tag: crate::Org::BouncyCastle::Bcpg::PacketTag, length: i64, oldFormat: bool) = ".ctor";
            inst fn _ctor_Stream0(outStr: __il::Gc<crate::System::IO::Stream>) = ".ctor";
        }
    }
}
