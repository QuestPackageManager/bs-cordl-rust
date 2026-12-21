use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+AccessControl+ControlFlags")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "ControlFlags")]
    enum ControlFlags: i32 {
        DiscretionaryAclAutoInheritRequired = 256i32,
        DiscretionaryAclAutoInherited = 1024i32,
        DiscretionaryAclDefaulted = 8i32,
        DiscretionaryAclPresent = 4i32,
        DiscretionaryAclProtected = 4096i32,
        DiscretionaryAclUntrusted = 64i32,
        GroupDefaulted = 2i32,
        None = 0i32,
        OwnerDefaulted = 1i32,
        RMControlValid = 16384i32,
        SelfRelative = 32768i32,
        ServerSecurity = 128i32,
        SystemAclAutoInheritRequired = 512i32,
        SystemAclAutoInherited = 2048i32,
        SystemAclDefaulted = 32i32,
        SystemAclPresent = 16i32,
        SystemAclProtected = 8192i32,
    }
}
