import pkg from '../../package.json';

/** Facts shown in the About dialog. The version comes from package.json so it cannot drift. */
export interface AboutInfo {
  name: string;
  version: string;
  developerNick: string;
  repositoryUrl: string;
  licenseName: string;
  licenseUrl: string;
}

const REPOSITORY_URL = 'https://github.com/leoalves43/MamuteSQL';

export const ABOUT_INFO: AboutInfo = {
  name: 'MamuteSQL',
  version: pkg.version,
  developerNick: 'LeoAlves43',
  repositoryUrl: REPOSITORY_URL,
  licenseName: 'Apache License 2.0',
  licenseUrl: `${REPOSITORY_URL}/blob/main/LICENSE`,
};
