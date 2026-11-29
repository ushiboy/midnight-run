/** As long as browsers keep a cookie (Chrome caps it at 400 days). */
const MAX_AGE_S = 400 * 24 * 60 * 60;

function cookieFlag(name: string) {
  return {
    isSet: () => document.cookie.split('; ').includes(`${name}=1`),
    set: () => {
      document.cookie = `${name}=1; max-age=${MAX_AGE_S}; path=/; SameSite=Lax`;
    },
    clear: () => {
      document.cookie = `${name}=; max-age=0; path=/; SameSite=Lax`;
    },
  };
}

export const skipHelpOnStart = cookieFlag('midnight_run_skip_help');
export const skipInstallBanner = cookieFlag('midnight_run_skip_install');
