/** Mirrors the Rust models and DTOs serialized into Inertia props. */

export type Role = 'regular_user' | 'admin';

export type User = {
    id: number;
    name: string;
    email: string;
    role: Role;
    created_at: string;
};

export type Author = {
    id: number;
    name: string;
    slug: string;
    bio: string | null;
};

export type Book = {
    id: number;
    author_id: number;
    title: string;
    summary: string | null;
    published_year: number | null;
    cover_url: string | null;
    author?: Author;
    reviews_count?: number;
    reviews_avg_rating?: number | null;
};

export type ReviewItem = {
    id: number;
    rating: number;
    body: string;
    reviewer: string;
    created_at: string;
    can_delete: boolean;
};

export type PaginatorLink = {
    url: string | null;
    label: string;
    active: boolean;
};

export type Paginator<T> = {
    data: T[];
    current_page: number;
    last_page: number;
    total: number;
    from: number | null;
    to: number | null;
    links: PaginatorLink[];
};

export type SharedProps = {
    name: string;
    auth: {
        user: User | null;
        can: {
            manage_books: boolean;
            manage_users: boolean;
        };
    };
};
