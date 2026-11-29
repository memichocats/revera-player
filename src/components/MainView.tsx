import React, { Suspense, lazy } from 'react'
import { Routes, Route, Navigate } from 'react-router-dom'
import { HomeView } from './views/HomeView'
import { SearchView } from './views/SearchView'
import { LibraryView } from './views/LibraryView'
import { PlaylistView } from './views/PlaylistView'
import { SettingsView } from './views/SettingsView'
import { SourceView } from './views/SourceView'

const LoadingFallback = () => (
  <div className="flex-1 flex items-center justify-center">
    <div className="flex flex-col items-center gap-4">
      <div className="spinner"></div>
      <p className="text-gray-400">Cargando...</p>
    </div>
  </div>
)

export const MainView: React.FC = () => {
  return (
    <main className="flex-1 overflow-hidden">
      <Suspense fallback={<LoadingFallback />}>
        <Routes>
          <Route path="/" element={<HomeView />} />
          <Route path="/search" element={<SearchView />} />
          <Route path="/library" element={<LibraryView />} />
          <Route path="/playlist/:id" element={<PlaylistView />} />
          <Route path="/settings" element={<SettingsView />} />
          <Route path="/source/:sourceId" element={<SourceView />} />
          <Route path="*" element={<Navigate to="/" replace />} />
        </Routes>
      </Suspense>
    </main>
  )
}