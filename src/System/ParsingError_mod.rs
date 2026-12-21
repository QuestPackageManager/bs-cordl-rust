use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ParsingError")]
cordl_type! {
    #[il2cpp("System", "ParsingError")]
    enum ParsingError: i32 {
        BadAuthority = 3i32,
        BadAuthorityTerminator = 11i32,
        BadFormat = 1i32,
        BadHostName = 8i32,
        BadPort = 10i32,
        BadScheme = 2i32,
        CannotCreateRelative = 12i32,
        EmptyUriString = 4i32,
        MustRootedPath = 7i32,
        NonEmptyHost = 9i32,
        None = 0i32,
        SchemeLimit = 5i32,
        SizeLimit = 6i32,
    }
}
