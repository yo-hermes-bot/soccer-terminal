const ADDRESS_PATTERN = /^0x[0-9a-fA-F]{40}$/;
const STORAGE_KEY = 'soccer-terminal:wallet';

interface EthereumRequestArgs {
    method: string;
    params?: unknown;
}

interface EthereumProvider {
    request(args: EthereumRequestArgs): Promise<unknown>;
}

declare global {
    interface Window {
        ethereum?: EthereumProvider;
    }
}

export function isValidAddress(address: string): boolean {
    return ADDRESS_PATTERN.test(address);
}

export function shortAddress(address: string): string {
    if (address.length <= 10) {
        return address;
    }

    return `${address.slice(0, 6)}…${address.slice(-4)}`;
}

export function loadStoredAddress(): string | null {
    if (typeof window === 'undefined') {
        return null;
    }

    try {
        return window.localStorage.getItem(STORAGE_KEY);
    } catch {
        return null;
    }
}

export function storeAddress(address: string): void {
    if (typeof window === 'undefined') {
        return;
    }

    try {
        window.localStorage.setItem(STORAGE_KEY, address);
    } catch {
        // Storage may be unavailable (private mode, SSR guards); navigation still carries the address.
    }
}

export async function connectInjected(): Promise<string> {
    if (typeof window === 'undefined' || !window.ethereum) {
        throw new Error('No injected wallet found. Paste an address instead.');
    }

    const accounts: unknown = await window.ethereum.request({ method: 'eth_requestAccounts' });

    if (Array.isArray(accounts)) {
        const first: unknown = accounts[0];

        if (typeof first === 'string' && first.length > 0) {
            return first;
        }
    }

    throw new Error('No account returned by the injected wallet.');
}
