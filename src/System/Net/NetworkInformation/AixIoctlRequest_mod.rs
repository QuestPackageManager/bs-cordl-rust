use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+AixIoctlRequest")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "AixIoctlRequest")]
    enum AixIoctlRequest: u32 {
        SIOCGIFCONF = 3222300997u32,
        SIOCGIFFLAGS = 3223873809u32,
        SIOCGIFMTU = 3223873878u32,
        SIOCGIFNETMASK = 3223873829u32,
        SIOCGSIZIFCONF = 1074030954u32,
    }
}
