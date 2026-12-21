use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+Headers+Parser")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "Parser", feature = "System+Net+Http+Headers+Parser")]
    class Parser: __il::Il2CppObject {
        types {
            #[cfg(feature = "System+Net+Http+Headers+Parser+DateTime")]
            pub DateTime = crate::System::Net::Http::Headers::Parser_DateTime;
            #[cfg(feature = "System+Net+Http+Headers+Parser+EmailAddress")]
            pub EmailAddress = crate::System::Net::Http::Headers::Parser_EmailAddress;
            #[cfg(feature = "System+Net+Http+Headers+Parser+Host")]
            pub Host = crate::System::Net::Http::Headers::Parser_Host;
            #[cfg(feature = "System+Net+Http+Headers+Parser+Int")]
            pub Int = crate::System::Net::Http::Headers::Parser_Int;
            #[cfg(feature = "System+Net+Http+Headers+Parser+Long")]
            pub Long = crate::System::Net::Http::Headers::Parser_Long;
            #[cfg(feature = "System+Net+Http+Headers+Parser+MD5")]
            pub MD5 = crate::System::Net::Http::Headers::Parser_MD5;
            #[cfg(feature = "System+Net+Http+Headers+Parser+TimeSpanSeconds")]
            pub TimeSpanSeconds = crate::System::Net::Http::Headers::Parser_TimeSpanSeconds;
            #[cfg(feature = "System+Net+Http+Headers+Parser+Token")]
            pub Token = crate::System::Net::Http::Headers::Parser_Token;
            #[cfg(feature = "System+Net+Http+Headers+Parser+Uri")]
            pub Uri = crate::System::Net::Http::Headers::Parser_Uri;
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+Http+Headers+Parser+DateTime")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "Parser/DateTime", feature = "System+Net+Http+Headers+Parser+DateTime")]
    class Parser_DateTime: __il::Il2CppObject {
        methods {
            static fn TryParse(input: __il::Gc<__il::Il2CppString>, result: __il::ByRefMut<crate::System::DateTimeOffset>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+Http+Headers+Parser+EmailAddress")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "Parser/EmailAddress", feature = "System+Net+Http+Headers+Parser+EmailAddress")]
    class Parser_EmailAddress: __il::Il2CppObject {
        methods {
            static fn TryParse(input: __il::Gc<__il::Il2CppString>, result: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+Http+Headers+Parser+Host")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "Parser/Host", feature = "System+Net+Http+Headers+Parser+Host")]
    class Parser_Host: __il::Il2CppObject {
        methods {
            static fn TryParse(input: __il::Gc<__il::Il2CppString>, result: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+Http+Headers+Parser+Int")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "Parser/Int", feature = "System+Net+Http+Headers+Parser+Int")]
    class Parser_Int: __il::Il2CppObject {
        methods {
            static fn TryParse(input: __il::Gc<__il::Il2CppString>, result: __il::ByRefMut<i32>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+Http+Headers+Parser+Long")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "Parser/Long", feature = "System+Net+Http+Headers+Parser+Long")]
    class Parser_Long: __il::Il2CppObject {
        methods {
            static fn TryParse(input: __il::Gc<__il::Il2CppString>, result: __il::ByRefMut<i64>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+Http+Headers+Parser+MD5")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "Parser/MD5", feature = "System+Net+Http+Headers+Parser+MD5")]
    class Parser_MD5: __il::Il2CppObject {
        methods {
            static fn TryParse(input: __il::Gc<__il::Il2CppString>, result: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u8>>>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+Http+Headers+Parser+TimeSpanSeconds")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "Parser/TimeSpanSeconds", feature = "System+Net+Http+Headers+Parser+TimeSpanSeconds")]
    class Parser_TimeSpanSeconds: __il::Il2CppObject {
        methods {
            static fn TryParse(input: __il::Gc<__il::Il2CppString>, result: __il::ByRefMut<crate::System::TimeSpan>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+Http+Headers+Parser+Token")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "Parser/Token", feature = "System+Net+Http+Headers+Parser+Token")]
    class Parser_Token: __il::Il2CppObject {
        methods {
            static fn Check(s: __il::Gc<__il::Il2CppString>);
            static fn TryCheck(s: __il::Gc<__il::Il2CppString>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+Http+Headers+Parser+Uri")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "Parser/Uri", feature = "System+Net+Http+Headers+Parser+Uri")]
    class Parser_Uri: __il::Il2CppObject {
        methods {
            static fn TryParse(input: __il::Gc<__il::Il2CppString>, result: __il::ByRefMut<__il::Gc<crate::System::Uri>>) -> bool;
        }
    }
}
