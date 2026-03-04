
export type RouteKey =
  | 'dashboard' | 'endpoints' | 'jobs' | 'policies' | 'scan' | 'runs' | 'capsules' | 'logs' | 'settings';

export interface NavItem {
  key: RouteKey;
  path: string;
  titleKey: string;
  icon: string;         
  group: 'operations' | 'observability' | 'admin';
}

export const routes: NavItem[] = [
  { key: 'dashboard', path: '/',           titleKey: 'nav.dashboard', icon: 'LayoutDashboard', group: 'operations' },
  { key: 'endpoints', path: '/endpoints',  titleKey: 'nav.endpoints', icon: 'ServerCog',       group: 'operations' },
  { key: 'jobs',      path: '/jobs',       titleKey: 'nav.jobs',      icon: 'Workflow',        group: 'operations' },
  { key: 'policies',  path: '/policies',   titleKey: 'nav.policies',  icon: 'ShieldCheck',     group: 'operations' },
  { key: 'scan',      path: '/scan',       titleKey: 'nav.scan',      icon: 'Radar',           group: 'observability' },
  { key: 'runs',      path: '/runs',       titleKey: 'nav.runs',      icon: 'Timer',           group: 'observability' },
  { key: 'capsules',  path: '/capsules',   titleKey: 'nav.capsules',  icon: 'PackageCheck',    group: 'observability' },
  { key: 'logs',      path: '/logs',       titleKey: 'nav.logs',      icon: 'ScrollText',      group: 'observability' },
  { key: 'settings',  path: '/settings',   titleKey: 'nav.settings',  icon: 'Settings',        group: 'admin' }
];

export function titleForPath(pathname: string): string | undefined {
  const found = routes.find(r => r.path === pathname);
  if (found) return found.titleKey;
  
  for (const r of routes) {
    if (r.path !== '/' && pathname.startsWith(r.path)) return r.titleKey;
  }
  return undefined;
}

export const groupedNav = () => {
  const groups: Record<string, NavItem[]> = {};
  for (const r of routes) {
    groups[r.group] = groups[r.group] || [];
    groups[r.group].push(r);
  }
  return groups;
};

