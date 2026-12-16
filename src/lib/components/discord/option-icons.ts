// One lucide icon per Discord option, drawn in the row's tile. Kept apart from discord-options.ts,
// which stays plain TypeScript so the tests can load it.

import type { IconComponent } from '../../icon';
import type { DiscordKey } from '../../discord-types';
import AppWindow from 'lucide-svelte/icons/app-window';
import Ban from 'lucide-svelte/icons/ban';
import Clock from 'lucide-svelte/icons/clock';
import FileText from 'lucide-svelte/icons/file-text';
import Gamepad2 from 'lucide-svelte/icons/gamepad-2';
import Hash from 'lucide-svelte/icons/hash';
import IdCard from 'lucide-svelte/icons/id-card';
import Image from 'lucide-svelte/icons/image';
import ImagePlay from 'lucide-svelte/icons/image-play';
import Layers from 'lucide-svelte/icons/layers';
import Library from 'lucide-svelte/icons/library';
import Link from 'lucide-svelte/icons/link';
import List from 'lucide-svelte/icons/list';
import MousePointerClick from 'lucide-svelte/icons/mouse-pointer-click';
import PartyPopper from 'lucide-svelte/icons/party-popper';
import Power from 'lucide-svelte/icons/power';
import Replace from 'lucide-svelte/icons/replace';
import Rows2 from 'lucide-svelte/icons/rows-2';
import Shield from 'lucide-svelte/icons/shield';
import Tag from 'lucide-svelte/icons/tag';
import Timer from 'lucide-svelte/icons/timer';
import Trophy from 'lucide-svelte/icons/trophy';
import Type from 'lucide-svelte/icons/type';
import Users from 'lucide-svelte/icons/users';

export const OPTION_ICONS: Record<DiscordKey, IconComponent> = {
  enabled: Power,
  privacy: Shield,
  hideAdult: Ban,
  hideUnfocused: AppWindow,
  idleHideMinutes: Clock,
  rules: List,
  line1: Type,
  line2: Rows2,
  buttons: Link,
  memberList: Users,
  steamFields: Gamepad2,
  steamKeys: Hash,
  unresolved: Replace,
  fallbackText: FileText,
  achievementFlashSeconds: Trophy,
  party: PartyPopper,
  timer: Timer,
  largeImage: Image,
  smallImage: ImagePlay,
  smallImageText: Tag,
  clickable: MousePointerClick,
  name: IdCard,
  applicationId: Layers,
  largeImageText: Type,
  browsing: Library,
};
