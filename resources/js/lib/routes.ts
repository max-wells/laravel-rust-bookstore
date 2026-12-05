/** Every URL the frontend links or submits to. Mirrors `src/features/<slice>/routes.rs`. */
export const routes = {
    home: '/',
    login: '/login',
    logout: '/logout',
    books: {
        index: '/books',
        store: '/books',
        create: '/books/create',
        show: (id: number) => `/books/${id}`,
        edit: (id: number) => `/books/${id}/edit`,
        update: (id: number) => `/books/${id}`,
        destroy: (id: number) => `/books/${id}`,
        reviews: (id: number) => `/books/${id}/reviews`,
    },
    authors: {
        store: '/authors',
        create: '/authors/create',
        show: (slug: string) => `/authors/${slug}`,
        edit: (slug: string) => `/authors/${slug}/edit`,
        update: (slug: string) => `/authors/${slug}`,
    },
    reviews: {
        destroy: (id: number) => `/reviews/${id}`,
    },
    users: {
        index: '/admin/users',
        update: (id: number) => `/admin/users/${id}`,
    },
} as const;
