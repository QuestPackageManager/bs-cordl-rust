use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+Utils+NtpPacket")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "NtpPacket", feature = "LiteNetLib+Utils+NtpPacket")]
    class NtpPacket: __il::Il2CppObject {
        fields {
            pub _Bytes_k__BackingField: __il::Gc<__il::Il2CppArray<u8>>,
            pub _DestinationTimestamp_k__BackingField: crate::System::Nullable_1<crate::System::DateTime>,
        }
        methods {
            inst fn CheckTimestamps();
            static fn FromServerResponse(bytes: __il::Gc<__il::Il2CppArray<u8>>, destinationTimestamp: crate::System::DateTime) -> __il::Gc<crate::LiteNetLib::Utils::NtpPacket>;
            inst fn GetDateTime64(offset: i32) -> crate::System::Nullable_1<crate::System::DateTime>;
            inst fn GetInt32BE(offset: i32) -> i32;
            inst fn GetTimeSpan32(offset: i32) -> crate::System::TimeSpan;
            inst fn GetUInt32BE(offset: i32) -> u32;
            inst fn GetUInt64BE(offset: i32) -> u64;
            ctor fn New_0();
            ctor fn New_Il2CppArray1(bytes: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn SetDateTime64(offset: i32, value: crate::System::Nullable_1<crate::System::DateTime>);
            inst fn SetUInt64BE(offset: i32, value: u64);
            static fn SwapEndianness_u32_0(x: u32) -> u32 = "SwapEndianness";
            static fn SwapEndianness_u64_1(x: u64) -> u64 = "SwapEndianness";
            inst fn ValidateReply();
            inst fn ValidateRequest();
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppArray1(bytes: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_Bytes() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_CorrectionOffset() -> crate::System::TimeSpan;
            inst fn get_DestinationTimestamp() -> crate::System::Nullable_1<crate::System::DateTime>;
            inst fn get_LeapIndicator() -> crate::LiteNetLib::Utils::NtpLeapIndicator;
            inst fn get_Mode() -> crate::LiteNetLib::Utils::NtpMode;
            inst fn get_OriginTimestamp() -> crate::System::Nullable_1<crate::System::DateTime>;
            inst fn get_Poll() -> i32;
            inst fn get_Precision() -> i32;
            inst fn get_ReceiveTimestamp() -> crate::System::Nullable_1<crate::System::DateTime>;
            inst fn get_ReferenceId() -> u32;
            inst fn get_ReferenceTimestamp() -> crate::System::Nullable_1<crate::System::DateTime>;
            inst fn get_RootDelay() -> crate::System::TimeSpan;
            inst fn get_RootDispersion() -> crate::System::TimeSpan;
            inst fn get_RoundTripTime() -> crate::System::TimeSpan;
            inst fn get_Stratum() -> i32;
            inst fn get_TransmitTimestamp() -> crate::System::Nullable_1<crate::System::DateTime>;
            inst fn get_VersionNumber() -> i32;
            inst fn set_Bytes(value: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn set_DestinationTimestamp(value: crate::System::Nullable_1<crate::System::DateTime>);
            inst fn set_Mode(value: crate::LiteNetLib::Utils::NtpMode);
            inst fn set_TransmitTimestamp(value: crate::System::Nullable_1<crate::System::DateTime>);
            inst fn set_VersionNumber(value: i32);
        }
    }
}
