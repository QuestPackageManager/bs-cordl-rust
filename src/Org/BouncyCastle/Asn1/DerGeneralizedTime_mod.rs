use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+DerGeneralizedTime")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "DerGeneralizedTime", feature = "Org+BouncyCastle+Asn1+DerGeneralizedTime")]
    class DerGeneralizedTime: crate::Org::BouncyCastle::Asn1::Asn1Object {
        fields {
            pub _cordl_time: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(7) fn Asn1Equals(asn1Object: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>) -> bool;
            virtual(8) fn Asn1GetHashCode() -> i32;
            inst fn CalculateGmtOffset() -> __il::Gc<__il::Il2CppString>;
            static fn Convert(_cordl_time: i32) -> __il::Gc<__il::Il2CppString>;
            virtual(6) fn Encode(derOut: __il::Gc<crate::Org::BouncyCastle::Asn1::DerOutputStream>);
            inst fn FString(count: i32) -> __il::Gc<__il::Il2CppString>;
            static fn GetInstance_Asn1TaggedObject__cordl_bool1(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime> = "GetInstance";
            static fn GetInstance_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime> = "GetInstance";
            inst fn GetOctets() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetTime() -> __il::Gc<__il::Il2CppString>;
            ctor fn New_DateTime1(_cordl_time: crate::System::DateTime);
            ctor fn New_Il2CppArray2(bytes: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppString0(_cordl_time: __il::Gc<__il::Il2CppString>);
            inst fn ParseDateString(s: __il::Gc<__il::Il2CppString>, format: __il::Gc<__il::Il2CppString>, makeUniversal: bool) -> crate::System::DateTime;
            inst fn ToDateTime() -> crate::System::DateTime;
            inst fn _ctor_DateTime1(_cordl_time: crate::System::DateTime) = ".ctor";
            inst fn _ctor_Il2CppArray2(bytes: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppString0(_cordl_time: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_HasFractionalSeconds() -> bool;
            inst fn get_TimeString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
