# Leptos Cloudflare Worker with Supabase Authentication

This template demonstrates a full-stack Rust web application using [Leptos](https://leptos.dev/) deployed on Cloudflare Workers with Supabase authentication. It includes support for server-side rendering (SSR), client hydration, and server functions with authentication powered by Supabase.

## Features

- **Leptos Framework**: Modern Rust framework for building web applications
- **Cloudflare Workers**: Edge computing platform for deployment
- **Supabase Authentication**: Email/password authentication with session management
- **Server-Side Rendering (SSR)**: Fast initial page loads and improved SEO
- **Client Hydration**: Interactive frontend after initial SSR
- **Server Functions**: API routes for backend functionality
- **Cookie-based Session Management**: Secure authentication with HttpOnly cookies
- **Tailwind CSS**: Utility-first CSS framework for styling

## Technology Stack

- **Frontend**: Leptos v0.8 with client-side hydration
- **Backend**: Axum server framework running on Cloudflare Workers
- **Authentication**: Supabase Auth integration
- **Styling**: Tailwind CSS with Lightning CSS optimization
- **State Management**: Leptos signals and reactive primitives
- **Routing**: Leptos router for client and server-side routing

## Authentication Flow

- User registration with email and password
- User login with session token management
- Protected routes that require authentication
- Session persistence with secure cookies
- User logout with token invalidation

Frontend assets are built using `cargo leptos` by compiling the crate with the `hydrate` feature. The backend module uses `workers-rs` and is built by compiling the crate using `worker-build` with the `ssr` feature. This is done automatically when using `wrangler` with the custom build command specified in `wrangler.toml`.

Frontend assets are served using Workers Assets. Any request which matches an asset path will be served directly and not invoke the Worker. Requests which do not match an asset path will invoke the Worker. This includes requests to `index.html` (which will be server-side rendered) and any server function (API) routes.

## Setup

[Cargo Leptos](https://github.com/leptos-rs/cargo-leptos) is required to build the project.

```
cargo install --locked cargo-leptos
```

You'll also need [Wrangler](https://developers.cloudflare.com/workers/wrangler/) to run or deploy the project:

```
npm install -g wrangler
```

## Environment Variables

Create a `.env` file in the project root with your Supabase credentials:

```
SUPABASE_URL=your_supabase_project_url
SUPABASE_ANON_KEY=your_supabase_anon_key
```

## Run Locally

```
npx wrangler dev
```

## Deploy

```
npx wrangler deploy
```

## Run Development Server

```
cargo leptos watch --bin-features tokio
```

## License

This project is licensed under the MIT License - see the LICENSE file for details.