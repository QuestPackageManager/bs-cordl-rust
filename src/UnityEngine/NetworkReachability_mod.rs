use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+NetworkReachability")]
cordl_type! {
    #[il2cpp("UnityEngine", "NetworkReachability")]
    enum NetworkReachability: i32 {
        NotReachable = 0i32,
        ReachableViaCarrierDataNetwork = 1i32,
        ReachableViaLocalAreaNetwork = 2i32,
    }
}
