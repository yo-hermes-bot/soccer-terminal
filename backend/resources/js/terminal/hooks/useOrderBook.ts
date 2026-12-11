import { useEffect, useState } from 'react';

import type { OrderBook } from '../types';

export function useOrderBook(
    venue: string,
    outcomeId: string | null,
    initial: OrderBook | null,
): { book: OrderBook | null; error: string | null; updatedAt: Date | null } {
    const [book, setBook] = useState<OrderBook | null>(initial);
    const [error, setError] = useState<string | null>(null);
    const [updatedAt, setUpdatedAt] = useState<Date | null>(null);

    useEffect(() => {
        setBook(initial);
        setError(null);
        setUpdatedAt(null);
    }, [venue, outcomeId, initial]);

    useEffect(() => {
        if (!venue || !outcomeId) {
            return;
        }

        const controller = new AbortController();
        let cancelled = false;

        const fetchBook = async (): Promise<void> => {
            try {
                const response = await fetch(
                    `/api/terminal/orderbook?venue=${encodeURIComponent(venue)}&outcome=${encodeURIComponent(outcomeId)}`,
                    { signal: controller.signal },
                );

                if (!response.ok) {
                    throw new Error(`Order book request failed (${response.status}).`);
                }

                const data = (await response.json()) as unknown as OrderBook;

                if (cancelled) {
                    return;
                }

                setBook(data);
                setError(null);
                setUpdatedAt(new Date());
            } catch (err) {
                if (cancelled || (err instanceof DOMException && err.name === 'AbortError')) {
                    return;
                }

                setError(err instanceof Error ? err.message : 'Failed to load order book.');
            }
        };

        void fetchBook();

        const interval = window.setInterval(() => {
            void fetchBook();
        }, 2000);

        return () => {
            cancelled = true;
            window.clearInterval(interval);
            controller.abort();
        };
    }, [venue, outcomeId]);

    return { book, error, updatedAt };
}
