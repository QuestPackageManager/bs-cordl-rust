use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+FriendAccessAllowedAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "FriendAccessAllowedAttribute", feature = "System+Runtime+CompilerServices+FriendAccessAllowedAttribute")]
    class FriendAccessAllowedAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
