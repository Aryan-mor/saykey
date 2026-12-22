import { useCallback, useEffect, useState } from "react";
import { subscribe } from "@/shared/ipc/transport";
import { parseRoute, routeHash, type Route } from "./routes";

/** The current route from the URL hash; the Rust side can navigate with `app://navigate`. */
export const useRoute = (): [Route, (route: Route) => void] => {
  const [route, setRoute] = useState(() => parseRoute(window.location.hash));
  useEffect(() => {
    const onHash = () => {
      setRoute(parseRoute(window.location.hash));
    };
    window.addEventListener("hashchange", onHash);
    const off = subscribe("app://navigate", (raw) => {
      window.location.hash = routeHash(parseRoute(raw));
    });
    return () => {
      window.removeEventListener("hashchange", onHash);
      off();
    };
  }, []);
  const navigate = useCallback((next: Route) => {
    window.location.hash = routeHash(next);
  }, []);
  return [route, navigate];
};
