pub mod operations {
    #![doc = r" [`When`](::httpmock::When) and [`Then`](::httpmock::Then)"]
    #![doc = r" wrappers for each operation. Each can be converted to"]
    #![doc = r" its inner type with a call to `into_inner()`. This can"]
    #![doc = r" be used to explicitly deviate from permitted values."]
    use crate::coverage_gaps_builder::*;
    pub struct GetAnimalWhen(::httpmock::When);
    impl GetAnimalWhen {
        pub fn new(inner: ::httpmock::When) -> Self {
            Self(
                inner
                    .method(::httpmock::Method::GET)
                    .path_matches(regex::Regex::new("^/animal$").unwrap()),
            )
        }

        pub fn into_inner(self) -> ::httpmock::When {
            self.0
        }
    }

    pub struct GetAnimalThen(::httpmock::Then);
    impl GetAnimalThen {
        pub fn new(inner: ::httpmock::Then) -> Self {
            Self(inner)
        }

        pub fn into_inner(self) -> ::httpmock::Then {
            self.0
        }

        pub fn ok(self, value: &types::Animal) -> Self {
            Self(
                self.0
                    .status(200u16)
                    .header("content-type", "application/json")
                    .json_body_obj(value),
            )
        }
    }

    pub struct GetFreeformMapWhen(::httpmock::When);
    impl GetFreeformMapWhen {
        pub fn new(inner: ::httpmock::When) -> Self {
            Self(
                inner
                    .method(::httpmock::Method::GET)
                    .path_matches(regex::Regex::new("^/freeform-map$").unwrap()),
            )
        }

        pub fn into_inner(self) -> ::httpmock::When {
            self.0
        }
    }

    pub struct GetFreeformMapThen(::httpmock::Then);
    impl GetFreeformMapThen {
        pub fn new(inner: ::httpmock::Then) -> Self {
            Self(inner)
        }

        pub fn into_inner(self) -> ::httpmock::Then {
            self.0
        }

        pub fn ok(self, value: &types::FreeformMap) -> Self {
            Self(
                self.0
                    .status(200u16)
                    .header("content-type", "application/json")
                    .json_body_obj(value),
            )
        }
    }

    pub struct GetStringMapWhen(::httpmock::When);
    impl GetStringMapWhen {
        pub fn new(inner: ::httpmock::When) -> Self {
            Self(
                inner
                    .method(::httpmock::Method::GET)
                    .path_matches(regex::Regex::new("^/string-map$").unwrap()),
            )
        }

        pub fn into_inner(self) -> ::httpmock::When {
            self.0
        }
    }

    pub struct GetStringMapThen(::httpmock::Then);
    impl GetStringMapThen {
        pub fn new(inner: ::httpmock::Then) -> Self {
            Self(inner)
        }

        pub fn into_inner(self) -> ::httpmock::Then {
            self.0
        }

        pub fn ok(self, value: &types::StringMap) -> Self {
            Self(
                self.0
                    .status(200u16)
                    .header("content-type", "application/json")
                    .json_body_obj(value),
            )
        }
    }

    pub struct GetStringOrIntWhen(::httpmock::When);
    impl GetStringOrIntWhen {
        pub fn new(inner: ::httpmock::When) -> Self {
            Self(
                inner
                    .method(::httpmock::Method::GET)
                    .path_matches(regex::Regex::new("^/string-or-int$").unwrap()),
            )
        }

        pub fn into_inner(self) -> ::httpmock::When {
            self.0
        }
    }

    pub struct GetStringOrIntThen(::httpmock::Then);
    impl GetStringOrIntThen {
        pub fn new(inner: ::httpmock::Then) -> Self {
            Self(inner)
        }

        pub fn into_inner(self) -> ::httpmock::Then {
            self.0
        }

        pub fn ok(self, value: &types::StringOrInt) -> Self {
            Self(
                self.0
                    .status(200u16)
                    .header("content-type", "application/json")
                    .json_body_obj(value),
            )
        }
    }
}

#[doc = r" An extension trait for [`MockServer`](::httpmock::MockServer) that"]
#[doc = r" adds a method for each operation. These are the equivalent of"]
#[doc = r" type-checked [`mock()`](::httpmock::MockServer::mock) calls."]
pub trait MockServerExt {
    fn get_animal<F>(&self, config_fn: F) -> ::httpmock::Mock<'_>
    where
        F: FnOnce(operations::GetAnimalWhen, operations::GetAnimalThen);
    fn get_freeform_map<F>(&self, config_fn: F) -> ::httpmock::Mock<'_>
    where
        F: FnOnce(operations::GetFreeformMapWhen, operations::GetFreeformMapThen);
    fn get_string_map<F>(&self, config_fn: F) -> ::httpmock::Mock<'_>
    where
        F: FnOnce(operations::GetStringMapWhen, operations::GetStringMapThen);
    fn get_string_or_int<F>(&self, config_fn: F) -> ::httpmock::Mock<'_>
    where
        F: FnOnce(operations::GetStringOrIntWhen, operations::GetStringOrIntThen);
}

impl MockServerExt for ::httpmock::MockServer {
    fn get_animal<F>(&self, config_fn: F) -> ::httpmock::Mock<'_>
    where
        F: FnOnce(operations::GetAnimalWhen, operations::GetAnimalThen),
    {
        self.mock(|when, then| {
            config_fn(
                operations::GetAnimalWhen::new(when),
                operations::GetAnimalThen::new(then),
            )
        })
    }

    fn get_freeform_map<F>(&self, config_fn: F) -> ::httpmock::Mock<'_>
    where
        F: FnOnce(operations::GetFreeformMapWhen, operations::GetFreeformMapThen),
    {
        self.mock(|when, then| {
            config_fn(
                operations::GetFreeformMapWhen::new(when),
                operations::GetFreeformMapThen::new(then),
            )
        })
    }

    fn get_string_map<F>(&self, config_fn: F) -> ::httpmock::Mock<'_>
    where
        F: FnOnce(operations::GetStringMapWhen, operations::GetStringMapThen),
    {
        self.mock(|when, then| {
            config_fn(
                operations::GetStringMapWhen::new(when),
                operations::GetStringMapThen::new(then),
            )
        })
    }

    fn get_string_or_int<F>(&self, config_fn: F) -> ::httpmock::Mock<'_>
    where
        F: FnOnce(operations::GetStringOrIntWhen, operations::GetStringOrIntThen),
    {
        self.mock(|when, then| {
            config_fn(
                operations::GetStringOrIntWhen::new(when),
                operations::GetStringOrIntThen::new(then),
            )
        })
    }
}
