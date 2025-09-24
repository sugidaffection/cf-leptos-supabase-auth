use std::sync::Arc;

#[cfg(feature = "ssr")]
use axum::http::{header::SET_COOKIE, HeaderValue};
#[cfg(feature = "ssr")]
use axum::Extension;
#[cfg(feature = "ssr")]
use axum_extra::extract::cookie::{Cookie, SameSite};
use leptos::{logging, prelude::*};
#[cfg(feature = "ssr")]
use leptos_axum::extract;
use serde_json::json;
use supabase_auth::models::{
    AuthClient, EmailSignUpResult, LogoutScope, SignUpWithPasswordOptions,
};
#[cfg(feature = "tokio")]
use tokio::time::{sleep, Duration};
use validator::Validate;

use crate::models::{LoginRequest, RegisterRequest, User};

#[server(LoginWithEmailAndPassword, "/api")]
#[cfg_attr(feature = "worker", worker::send)]
pub async fn login_with_email_and_password(req: LoginRequest) -> Result<User, ServerFnError> {
    // Validate the request
    if let Err(validation_errors) = req.validate() {
        // Log validation errors internally
        leptos::logging::error!("Login validation failed: {:?}", validation_errors);
        // Return user-friendly error message
        return Err(ServerFnError::ServerError(
            "Invalid email or password".to_string(),
        ));
    }

    // Simulate network delay (only when tokio feature is enabled)
    #[cfg(feature = "tokio")]
    sleep(Duration::from_millis(300)).await;

    let auth_client = match extract::<Extension<Arc<AuthClient>>>().await {
        Ok(Extension(auth_client)) => auth_client,
        Err(err) => {
            logging::error!("Failed to extract AuthClient: {:?}", err);
            return Err(ServerFnError::ServerError(
                "Something went wrong".to_string(),
            ));
        }
    };

    let session = match auth_client
        .login_with_email(&req.email, &req.password)
        .await
    {
        Ok(auth_result) => auth_result,
        Err(supabase_auth::error::Error::AuthError { status, message }) => {
            logging::error!("Failed to login: Status {} - {}", status, message);
            if status == 400 && message == "Invalid login credentials" {
                return Err(ServerFnError::ServerError(
                    "Invalid email or password".to_string(),
                ));
            }
            // For other AuthError cases, log the details and return a generic message
            return Err(ServerFnError::ServerError(
                "Authentication failed".to_string(),
            ));
        }
        Err(err) => {
            logging::error!("Failed to login: {:?}", err);
            // For all other error types, log the details and return a generic message
            return Err(ServerFnError::ServerError(
                "Authentication failed".to_string(),
            ));
        }
    };

    let access_token = session.access_token;
    let refresh_token = session.refresh_token;
    let user = session.user;

    let response = expect_context::<leptos_axum::ResponseOptions>();
    let cookie = Cookie::build(("sb-access-token", access_token))
        .same_site(SameSite::Strict)
        .http_only(true)
        .path("/")
        .build();

    let cookie_header = match HeaderValue::from_str(&cookie.to_string()) {
        Ok(cookie) => cookie,
        Err(_) => {
            logging::error!("Failed to create cookie header for access token");
            return Err(ServerFnError::ServerError("Operation failed".to_string()));
        }
    };

    response.append_header(SET_COOKIE, cookie_header);

    let cookie = Cookie::build(("sb-refresh-token", refresh_token))
        .same_site(SameSite::Strict)
        .http_only(true)
        .path("/")
        .build();

    let cookie_header = match HeaderValue::from_str(&cookie.to_string()) {
        Ok(cookie) => cookie,
        Err(_) => {
            logging::error!("Failed to create cookie header for refresh token");
            return Err(ServerFnError::ServerError("Operation failed".to_string()));
        }
    };

    response.append_header(SET_COOKIE, cookie_header);

    Ok(User {
        id: user.id.to_string(),
        email: user.email,
        created_at: user.created_at,
    })
}

#[server(RegisterWithEmailAndPassword, "/api")]
#[cfg_attr(feature = "worker", worker::send)]
pub async fn register_with_email_and_password(req: RegisterRequest) -> Result<User, ServerFnError> {
    // Validate the request
    if let Err(validation_errors) = req.validate() {
        // Log validation errors internally
        leptos::logging::error!("Registration validation failed: {:?}", validation_errors);
        // Return user-friendly error message
        return Err(ServerFnError::ServerError(
            "Invalid registration information".to_string(),
        ));
    }

    // Simulate network delay (only when tokio feature is enabled)
    #[cfg(feature = "tokio")]
    sleep(Duration::from_millis(300)).await;

    let auth_client = match extract::<Extension<Arc<AuthClient>>>().await {
        Ok(Extension(auth_client)) => auth_client,
        Err(err) => {
            logging::error!("Failed to extract AuthClient: {:?}", err);
            return Err(ServerFnError::ServerError(
                "Something went wrong".to_string(),
            ));
        }
    };

    let session = match auth_client
        .sign_up_with_email_and_password(
            &req.email,
            &req.password,
            Some(SignUpWithPasswordOptions {
                data: Some(json!({"fullname": &req.fullname})),
                email_redirect_to: None,
                captcha_token: None,
            }),
        )
        .await
    {
        Ok(EmailSignUpResult::SessionResult(auth_result)) => auth_result,
        Ok(_) => {
            logging::error!("Failed to register: Registration type not supported");
            return Err(ServerFnError::ServerError(
                "Registration failed".to_string(),
            ));
        }
        Err(err) => {
            logging::error!("Failed to register: {:?}", err);
            // Hide internal error details and provide user-friendly message
            return Err(ServerFnError::ServerError(
                "Registration failed".to_string(),
            ));
        }
    };

    let access_token = session.access_token;
    let refresh_token = session.refresh_token;
    let user = session.user;

    let response = expect_context::<leptos_axum::ResponseOptions>();
    let cookie = Cookie::build(("sb-access-token", access_token))
        .same_site(SameSite::Strict)
        .http_only(true)
        .build();

    let cookie_header = match HeaderValue::from_str(&cookie.to_string()) {
        Ok(cookie) => cookie,
        Err(_) => {
            logging::error!("Failed to create cookie header for access token during registration");
            return Err(ServerFnError::ServerError(
                "Registration failed".to_string(),
            ));
        }
    };

    response.append_header(SET_COOKIE, cookie_header);

    let cookie = Cookie::build(("sb-refresh-token", refresh_token))
        .same_site(SameSite::Strict)
        .http_only(true)
        .path("/")
        .build();

    let cookie_header = match HeaderValue::from_str(&cookie.to_string()) {
        Ok(cookie) => cookie,
        Err(_) => {
            logging::error!("Failed to create cookie header for refresh token during registration");
            return Err(ServerFnError::ServerError(
                "Registration failed".to_string(),
            ));
        }
    };

    response.append_header(SET_COOKIE, cookie_header);

    Ok(User {
        id: user.id.to_string(),
        email: user.email,
        created_at: user.created_at,
    })
}

#[server(GetUser, "/api")]
#[cfg_attr(feature = "worker", worker::send)]
pub async fn get_user() -> Result<User, ServerFnError> {
    logging::log!("Getting user");
    #[cfg(feature = "tokio")]
    sleep(Duration::from_millis(300)).await;

    let auth_client = match extract::<Extension<Arc<AuthClient>>>().await {
        Ok(Extension(auth_client)) => auth_client,
        Err(err) => {
            logging::error!("Failed to extract AuthClient: {:?}", err);
            return Err(ServerFnError::ServerError(
                "Something went wrong".to_string(),
            ));
        }
    };

    let cookie_jar = match extract::<axum_extra::extract::CookieJar>().await {
        Ok(cookie_jar) => cookie_jar,
        Err(_) => {
            return Err(ServerFnError::ServerError(
                "Authentication failed".to_string(),
            ))
        }
    };

    let access_token = match cookie_jar.get("sb-access-token") {
        Some(cookie) => cookie.value().to_string(),
        None => {
            leptos_axum::redirect("/login");
            return Err(ServerFnError::ServerError(
                "Authentication required".to_string(),
            ));
        }
    };

    let user = match auth_client.get_user(&access_token).await {
        Ok(user) => user,
        Err(err) => {
            logging::error!("Failed to get user: {:?}", err);
            leptos_axum::redirect("/login");
            return Err(ServerFnError::ServerError(
                "Authentication failed".to_string(),
            ));
        }
    };

    Ok(User {
        id: user.id.to_string(),
        email: user.email,
        created_at: user.created_at,
    })
}

#[server(Logout, "/api")]
#[cfg_attr(feature = "worker", worker::send)]
pub async fn logout() -> Result<(), ServerFnError> {
    #[cfg(feature = "tokio")]
    sleep(Duration::from_millis(300)).await;

    let auth_client = match extract::<Extension<Arc<AuthClient>>>().await {
        Ok(Extension(auth_client)) => auth_client,
        Err(err) => {
            logging::error!("Failed to extract AuthClient: {:?}", err);
            return Err(ServerFnError::ServerError("Operation failed".to_string()));
        }
    };

    let cookie_jar = match extract::<axum_extra::extract::CookieJar>().await {
        Ok(cookie_jar) => cookie_jar,
        Err(_) => return Err(ServerFnError::ServerError("Operation failed".to_string())),
    };

    if let Some(access_token_cookie) = cookie_jar.get("sb-access-token") {
        let access_token = access_token_cookie.value();

        // Logout from Supabase
        if let Err(err) = auth_client
            .logout(Some(LogoutScope::Local), access_token)
            .await
        {
            // Log the actual error internally but don't expose it to the user
            logging::error!("Failed to logout from Supabase: {:?}", err);
            // We don't return an error to the user even if logout fails on the backend
            // as we're clearing the cookies locally anyway
        }
    }

    let cookie = Cookie::build("sb-access-token").removal().path("/").build();

    let response = expect_context::<leptos_axum::ResponseOptions>();

    if let Ok(cookie_header) = HeaderValue::from_str(&cookie.to_string()) {
        response.append_header(SET_COOKIE, cookie_header);
    } else {
        logging::error!("Failed to create cookie header for logout (access token)");
        // We don't return an error to the user even if we can't create the cookie header
        // as we're redirecting them to the login page anyway
    }

    let cookie = Cookie::build("sb-refresh-token")
        .removal()
        .path("/")
        .build();

    if let Ok(cookie_header) = HeaderValue::from_str(&cookie.to_string()) {
        response.append_header(SET_COOKIE, cookie_header);
    } else {
        logging::error!("Failed to create cookie header for logout (refresh token)");
        // We don't return an error to the user even if we can't create the cookie header
        // as we're redirecting them to the login page anyway
    }

    leptos::logging::log!("Logout the user");
    Ok(())
}
