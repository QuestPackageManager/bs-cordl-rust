use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+SupplementaryMetric")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "SupplementaryMetric", feature = "Oculus+Platform+Models+SupplementaryMetric")]
    class SupplementaryMetric: __il::Il2CppObject {
        fields {
            pub _cordl_ID: u64,
            pub Metric: i64,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
