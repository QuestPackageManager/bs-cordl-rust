use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Tsp+GenTimeAccuracy")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Tsp", "GenTimeAccuracy", feature = "Org+BouncyCastle+Tsp+GenTimeAccuracy")]
    class GenTimeAccuracy: __il::Il2CppObject {
        fields {
            pub accuracy: __il::Gc<crate::Org::BouncyCastle::Asn1::Tsp::Accuracy>,
        }
        methods {
            inst fn GetTimeComponent(_cordl_time: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>) -> i32;
            ctor fn New(accuracy: __il::Gc<crate::Org::BouncyCastle::Asn1::Tsp::Accuracy>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(accuracy: __il::Gc<crate::Org::BouncyCastle::Asn1::Tsp::Accuracy>) = ".ctor";
            inst fn get_Micros() -> i32;
            inst fn get_Millis() -> i32;
            inst fn get_Seconds() -> i32;
        }
    }
}
