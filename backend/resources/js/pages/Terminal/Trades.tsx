import TerminalLayout from '../../components/terminal/TerminalLayout';
import TradesTable from '../../components/terminal/TradesTable';
import type { Trade } from '../../terminal/types';

interface Props {
    trades: Trade[];
    venueErrors: string[];
    address: string;
}

export default function Trades({ trades, venueErrors, address }: Props) {
    return (
        <TerminalLayout address={address} venueErrors={venueErrors}>
            <section className="space-y-4">
                <div>
                    <h1 className="text-xl font-semibold text-white">Trades</h1>
                    <p className="mt-1 text-sm text-zinc-400">Historical trades for the connected wallet.</p>
                </div>
                <TradesTable trades={trades} />
            </section>
        </TerminalLayout>
    );
}
