import Palette from 'lucide-svelte/icons/palette';
import SlidersHorizontal from 'lucide-svelte/icons/sliders-horizontal';
import UserRound from 'lucide-svelte/icons/user-round';
import Gamepad2 from 'lucide-svelte/icons/gamepad-2';
import ScrollText from 'lucide-svelte/icons/scroll-text';
import Network from 'lucide-svelte/icons/network';
import Wifi from 'lucide-svelte/icons/wifi';
import LibraryBig from 'lucide-svelte/icons/library-big';
import Puzzle from 'lucide-svelte/icons/puzzle';
import Cpu from 'lucide-svelte/icons/cpu';
import Download from 'lucide-svelte/icons/download';
import Save from 'lucide-svelte/icons/save';
import Info from 'lucide-svelte/icons/info';
import HardDrive from 'lucide-svelte/icons/hard-drive';
import MessageSquare from 'lucide-svelte/icons/message-square';
import MonitorSmartphone from 'lucide-svelte/icons/monitor-smartphone';
import type { IconComponent } from '../../icon';

export type SettingsGroup = 'app' | 'games' | 'connections' | 'other';

export type SettingsSectionDef = {
  id: string;
  label: string;
  icon: IconComponent;
  /** A brand mark drawn instead of the lucide icon. */
  brand?: 'discord';
  keywords: string;
  group: SettingsGroup;
  /** One line under the page title. */
  subtitle: string;
  /** The preview column this page shows, if any. */
  preview?: 'mini' | 'discord';
};

export const GROUP_LABELS: { id: SettingsGroup; label: string }[] = [
  { id: 'app', label: 'App' },
  { id: 'games', label: 'Games' },
  { id: 'connections', label: 'Connections' },
  { id: 'other', label: '' },
];

export const SECTIONS: SettingsSectionDef[] = [
  { id: 'general', label: 'General', icon: SlidersHorizontal, group: 'app', keywords: 'startup start page drawer achievements trailers', subtitle: 'How Lapis starts and what it shows.' },
  { id: 'appearance', label: 'Appearance', icon: Palette, group: 'app', preview: 'mini', keywords: 'theme preset accent color artwork radius scale font', subtitle: 'Themes, colours, shape and text size.' },
  { id: 'identity', label: 'Identity', icon: UserRound, group: 'app', keywords: 'steam id account name language emulator fake profile avatar status friends recovery kit device visibility relay toast', subtitle: 'Your profile, recovery kit and the Steam account emulated games see.' },
  { id: 'play', label: 'Play', icon: Gamepad2, group: 'games', keywords: 'hud overlay companion suspend resume hotkey', subtitle: 'What happens while a game runs.' },
  { id: 'library', label: 'Library', icon: LibraryBig, group: 'games', keywords: 'folders games scan', subtitle: 'Where Lapis looks for your games.' },
  { id: 'saves', label: 'Saves', icon: Save, group: 'games', keywords: 'cloud snapshots profiles emulator per game shared', subtitle: 'Where games keep their saves.' },
  { id: 'processor', label: 'Processor', icon: Cpu, group: 'games', keywords: 'executable processor tool exe args output pattern timeout patch', subtitle: 'Tools that patch a game executable before it runs.' },
  { id: 'scripts', label: 'Scripts', icon: ScrollText, group: 'games', keywords: 'scripts hooks pre-launch post-exit powershell cmd shell', subtitle: 'Commands that run before and after a game.' },
  { id: 'sync', label: 'Devices & sync', icon: MonitorSmartphone, group: 'connections', keywords: 'devices device sync remotes cloud google drive onedrive dropbox s3 webdav folder nas passphrase encryption', subtitle: 'Keep your saves, playtime and library the same on all your devices.' },
  { id: 'discord', label: 'Discord', icon: MessageSquare, brand: 'discord', group: 'connections', preview: 'discord', keywords: 'discord presence rich status privacy activity', subtitle: 'What your Discord profile shows while you play. A game can override any of this in Edit Game.' },
  { id: 'p2p', label: 'P2P', icon: Network, group: 'connections', keywords: 'peer friends pairing p2p', subtitle: 'Pair with friends and send them games.' },
  { id: 'connection', label: 'Connection', icon: Wifi, group: 'connections', keywords: 'connection stun nat upnp ipv6 relay discovery firewall port reach friends', subtitle: 'How friends and your other devices reach this PC.' },
  { id: 'extensions', label: 'Extensions', icon: Puzzle, group: 'connections', keywords: 'providers metadata steam api key', subtitle: 'Settings for metadata providers.' },
  { id: 'downloads', label: 'Downloads', icon: Download, group: 'connections', keywords: 'bandwidth transfers', subtitle: 'How downloads and transfers behave.' },
  { id: 'storage', label: 'Data & storage', icon: HardDrive, group: 'other', keywords: 'disk space cache size clean data storage', subtitle: 'What Lapis keeps on this device.' },
  { id: 'about', label: 'About', icon: Info, group: 'other', keywords: 'version update updates release', subtitle: 'Version, updates and credits.' },
];
