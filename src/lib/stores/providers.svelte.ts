import { api } from '../api';
import {
  acquisitionProviders, metadataNamespaces, pickNamespace, type AcquisitionProvider,
} from '../registry-logic';
import type { RegistryDto } from '../registry-types';

const KEY = 'lapis.metadataProvider.v1';

function saved(): string | null {
  try {
    return localStorage.getItem(KEY);
  } catch {
    return null;
  }
}

/** What the engine registry says exists: metadata providers to search, sources to acquire from. */
class ProvidersStore {
  registry = $state<RegistryDto | null>(null);
  #choice = $state<string | null>(saved());
  #turn = 0;

  metadata = $derived(this.registry ? metadataNamespaces(this.registry) : []);
  /** The provider searches use: the saved choice while listed, else the first. */
  chosen = $derived(pickNamespace(this.metadata, this.#choice));
  acquisition = $derived<AcquisitionProvider[]>(this.registry ? acquisitionProviders(this.registry) : []);

  choose(namespace: string): void {
    this.#choice = namespace;
    try {
      localStorage.setItem(KEY, namespace);
    } catch {
      // Storage can be blocked; the choice still holds for this session.
    }
  }

  /** Reads the registry again. A failed read keeps what was known. */
  async load(): Promise<void> {
    const turn = ++this.#turn;
    try {
      const registry = await api.listRegistry();
      if (turn === this.#turn) this.registry = registry;
    } catch {
      // The Extensions view reports engine read problems; here the lists just stay as they were.
    }
  }
}

export const providers = new ProvidersStore();
