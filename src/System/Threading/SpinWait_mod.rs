use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+SpinWait")]
cordl_type! {
    #[il2cpp("System.Threading", "SpinWait", feature = "System+Threading+SpinWait")]
    struct SpinWait {
        fields {
            pub _count: i32,
        }
        methods {
            inst fn Reset();
            inst fn SpinOnceCore(sleep1Threshold: i32);
            inst fn SpinOnce_0() = "SpinOnce";
            inst fn SpinOnce_i32_1(sleep1Threshold: i32) = "SpinOnce";
            inst fn get_Count() -> i32;
            inst fn get_NextSpinWillYield() -> bool;
        }
    }
}
