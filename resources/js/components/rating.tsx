import { cn } from 'cn';
import { Star } from 'lucide-react';
import { useState } from 'react';

/** Mirrors `MIN_RATING..=MAX_RATING` in `src/features/reviews/review.rs`. */
export const MAX_RATING = 5;
const STARS = Array.from({ length: MAX_RATING }, (_, index) => index + 1);

export function Stars({ rating, className }: { rating: number; className?: string }) {
    return (
        <span className={cn('inline-flex gap-0.5', className)} aria-label={`${rating} out of ${MAX_RATING}`}>
            {STARS.map((star) => (
                <Star
                    key={star}
                    className={cn('size-3.5', star <= Math.round(rating) ? 'fill-brand text-brand' : 'text-border')}
                />
            ))}
        </span>
    );
}

/** Star buttons backed by a hidden input, so `<Form>` submits `name` like any field. */
export function StarsInput({ name }: { name: string }) {
    const [value, setValue] = useState(0);
    const [hover, setHover] = useState(0);
    const shown = hover || value;

    return (
        <div className="flex gap-1" onMouseLeave={() => setHover(0)}>
            <input type="hidden" name={name} value={value || ''} />
            {STARS.map((star) => (
                <button
                    key={star}
                    type="button"
                    aria-label={`${star} out of ${MAX_RATING}`}
                    aria-pressed={star === value}
                    onClick={() => setValue(star)}
                    onMouseEnter={() => setHover(star)}
                    className="cursor-pointer"
                >
                    <Star className={cn('size-6 text-brand transition-colors', star <= shown && 'fill-brand')} />
                </button>
            ))}
        </div>
    );
}
