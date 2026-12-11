import MarketTable from '../../components/terminal/MarketTable';
import TerminalLayout from '../../components/terminal/TerminalLayout';
import type { Market } from '../../terminal/types';

interface Props {
    markets: Market[];
    venueErrors: string[];
    address: string;
}

export default function Markets({ markets, venueErrors, address }: Props) {
    return (
        <TerminalLayout address={address} venueErrors={venueErrors}>
            <section className="space-y-4">
                <div>
                    <h1 className="text-xl font-semibold text-white">Soccer markets</h1>
                    <p className="mt-1 text-sm text-zinc-400">
                        Live soccer markets from Polymarket and HIP-4. Select an outcome to open its order book.
                    </p>
                </div>
                <MarketTable markets={markets} />
            </section>
        </TerminalLayout>
    );
}
