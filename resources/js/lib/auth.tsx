import { createContext, createSignal, onMount, useContext, type Accessor, type ParentComponent } from 'solid-js';
import { ApiError, apiRequest, type AuthUser } from './api';

interface AuthContextValue {
    user: Accessor<AuthUser | null>;
    loading: Accessor<boolean>;
    refresh: () => Promise<AuthUser | null>;
    setUser: (user: AuthUser | null) => void;
    logout: () => Promise<void>;
}

const AuthContext = createContext<AuthContextValue>();

export const AuthProvider: ParentComponent = (props) => {
    const [user, setUser] = createSignal<AuthUser | null>(null);
    const [loading, setLoading] = createSignal(true);

    const refresh = async (): Promise<AuthUser | null> => {
        try {
            const data = await apiRequest<{ user: AuthUser }>('/api/auth/me');
            setUser(data.user);
            return data.user;
        } catch (err) {
            if (err instanceof ApiError && (err.status === 401 || err.status === 403)) {
                setUser(null);
                return null;
            }
            setUser(null);
            return null;
        } finally {
            setLoading(false);
        }
    };

    const logout = async (): Promise<void> => {
        try {
            await apiRequest('/api/auth/logout', { method: 'POST' });
        } finally {
            setUser(null);
        }
    };

    onMount(() => {
        void refresh();
    });

    return (
        <AuthContext.Provider value={{ user, loading, refresh, setUser, logout }}>
            {props.children}
        </AuthContext.Provider>
    );
};

export function useAuth(): AuthContextValue {
    const ctx = useContext(AuthContext);
    if (!ctx) {
        throw new Error('useAuth must be used inside an AuthProvider');
    }
    return ctx;
}
