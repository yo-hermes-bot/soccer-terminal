import { router, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import { connectInjected, isValidAddress, storeAddress } from '../wallet';

export function useWallet(initialAddress: string): {
    address: string;
    connect: () => Promise<void>;
    setAddress: (address: string) => boolean;
} {
    const page = usePage();
    const [address, setLocalAddress] = useState(initialAddress);

    useEffect(() => {
        setLocalAddress(initialAddress);
    }, [initialAddress]);

    const navigateToAddress = (next: string): boolean => {
        if (!isValidAddress(next)) {
            return false;
        }

        storeAddress(next);
        setLocalAddress(next);

        const path = page.url.split('?')[0] || '/';
        router.get(path, { address: next }, { preserveScroll: true });

        return true;
    };

    const connect = async (): Promise<void> => {
        const connected = await connectInjected();
        navigateToAddress(connected);
    };

    const setAddress = (next: string): boolean => navigateToAddress(next.trim());

    return { address, connect, setAddress };
}
