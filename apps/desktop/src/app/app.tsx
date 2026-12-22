import { Onboarding } from "@/features/onboarding/onboarding";
import { SettingsLayout } from "@/features/settings/settings-layout";
import { AppProvider } from "@/shared/state/app-store";
import { TooltipProvider } from "@/shared/ui/tooltip";
import { useRoute } from "./use-route";

const Loading = () => <div className="grid h-full place-items-center" aria-busy />;

const Screens = () => {
  const [route, navigate] = useRoute();
  if (route.name === "onboarding") {
    return <Onboarding navigate={navigate} />;
  }
  return <SettingsLayout page={route.page} navigate={navigate} />;
};

/** The settings and onboarding window. */
export const App = () => (
  <AppProvider fallback={<Loading />}>
    <TooltipProvider>
      <Screens />
    </TooltipProvider>
  </AppProvider>
);
