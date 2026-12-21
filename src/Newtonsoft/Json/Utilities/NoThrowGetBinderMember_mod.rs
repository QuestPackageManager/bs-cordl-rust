use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+NoThrowGetBinderMember")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "NoThrowGetBinderMember", feature = "Newtonsoft+Json+Utilities+NoThrowGetBinderMember")]
    class NoThrowGetBinderMember: crate::System::Dynamic::GetMemberBinder {
        fields {
            pub _innerBinder: __il::Gc<crate::System::Dynamic::GetMemberBinder>,
        }
        methods {
            virtual(9) fn FallbackGetMember(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, errorSuggestion: __il::Gc<crate::System::Dynamic::DynamicMetaObject>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            ctor fn New(innerBinder: __il::Gc<crate::System::Dynamic::GetMemberBinder>);
            inst fn _ctor(innerBinder: __il::Gc<crate::System::Dynamic::GetMemberBinder>) = ".ctor";
        }
    }
}
