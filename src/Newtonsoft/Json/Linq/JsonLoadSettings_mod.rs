use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+JsonLoadSettings")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq", "JsonLoadSettings", feature = "Newtonsoft+Json+Linq+JsonLoadSettings")]
    class JsonLoadSettings: __il::Il2CppObject {
        fields {
            pub _commentHandling: crate::Newtonsoft::Json::Linq::CommentHandling,
            pub _lineInfoHandling: crate::Newtonsoft::Json::Linq::LineInfoHandling,
            pub _duplicatePropertyNameHandling: crate::Newtonsoft::Json::Linq::DuplicatePropertyNameHandling,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_CommentHandling() -> crate::Newtonsoft::Json::Linq::CommentHandling;
            inst fn get_DuplicatePropertyNameHandling() -> crate::Newtonsoft::Json::Linq::DuplicatePropertyNameHandling;
            inst fn get_LineInfoHandling() -> crate::Newtonsoft::Json::Linq::LineInfoHandling;
            inst fn set_CommentHandling(value: crate::Newtonsoft::Json::Linq::CommentHandling);
            inst fn set_DuplicatePropertyNameHandling(value: crate::Newtonsoft::Json::Linq::DuplicatePropertyNameHandling);
            inst fn set_LineInfoHandling(value: crate::Newtonsoft::Json::Linq::LineInfoHandling);
        }
    }
}
