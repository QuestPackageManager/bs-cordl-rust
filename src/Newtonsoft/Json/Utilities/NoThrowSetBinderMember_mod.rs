use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+NoThrowSetBinderMember")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "NoThrowSetBinderMember", feature = "Newtonsoft+Json+Utilities+NoThrowSetBinderMember")]
    class NoThrowSetBinderMember: crate::System::Dynamic::SetMemberBinder {
        fields {
            pub _innerBinder: __il::Gc<crate::System::Dynamic::SetMemberBinder>,
        }
        methods {
            virtual(9) fn FallbackSetMember(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, value: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, errorSuggestion: __il::Gc<crate::System::Dynamic::DynamicMetaObject>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            ctor fn New(innerBinder: __il::Gc<crate::System::Dynamic::SetMemberBinder>);
            inst fn _ctor(innerBinder: __il::Gc<crate::System::Dynamic::SetMemberBinder>) = ".ctor";
        }
    }
}
