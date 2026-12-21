use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Burst+SharedStatic")]
cordl_type! {
    #[il2cpp("Unity.Burst", "SharedStatic", feature = "Unity+Burst+SharedStatic")]
    class SharedStatic: __il::Il2CppObject {
        types {
            #[cfg(feature = "Unity+Burst+SharedStatic+PreserveAttribute")]
            pub PreserveAttribute = crate::Unity::Burst::SharedStatic_PreserveAttribute;
        }
        methods {
            static fn CheckResult(result: __il::Gc<__il::Il2CppObject>);
            static fn CheckSizeOf(sizeOf: u32);
            static fn GetOrCreateSharedStaticInternal(getHashCode64: i64, getSubHashCode64: i64, sizeOf: u32, alignment: u32) -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+SharedStatic+PreserveAttribute")]
cordl_type! {
    #[il2cpp("Unity.Burst", "SharedStatic/PreserveAttribute", feature = "Unity+Burst+SharedStatic+PreserveAttribute")]
    class SharedStatic_PreserveAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
