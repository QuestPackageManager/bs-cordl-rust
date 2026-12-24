use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+ITextPreprocessor")]
cordl_type! {
    #[il2cpp("TMPro", "ITextPreprocessor", feature = "TMPro+ITextPreprocessor")]
    interface ITextPreprocessor, contract = ITextPreprocessor_Methods {
        methods {
            virtual(0) fn PreprocessText(text: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
