import { describe, expect, it } from 'vitest';
import { ABOUT_INFO } from './aboutInfo';

describe('ABOUT_INFO', () => {
  it('takes the version from package.json in semver shape', () => {
    expect(ABOUT_INFO.version).toMatch(/^\d+\.\d+\.\d+/);
  });

  it('points the license link inside the repository', () => {
    expect(ABOUT_INFO.licenseUrl.startsWith(ABOUT_INFO.repositoryUrl)).toBe(true);
  });
});
