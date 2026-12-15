import { useEffect, useState } from "react";
import { AnimatePresence, MotionConfig, motion } from "motion/react";
import { aparecer, resorte } from "./components/ui/animacion";
import { listarUnidades, prepararEntorno, type EstadoAgentes, type Unidad } from "./api";
import { ConfiguracionView } from "./components/agente/ConfiguracionView";
import { PantallaCarga } from "./components/agente/PantallaCarga";
import { ModalConectarProveedor, RequiereAgente } from "./components/agente/RequiereAgente";
import { ChatPanel } from "./components/chat/ChatPanel";
import { QuizView } from "./components/quiz/QuizView";
import { BotonBarraLateral } from "./components/sidebar/BotonBarraLateral";
import { Sidebar } from "./components/sidebar/Sidebar";
import { useBarraLateral } from "./components/sidebar/useBarraLateral";
import { TopBar } from "./components/topbar/TopBar";
import { AgregarUnidadModal } from "./components/unidades/AgregarUnidadModal";
import { CalendarioUnidades } from "./components/unidades/CalendarioUnidades";
import { InicializacionView } from "./components/unidades/InicializacionView";
import { ResumenConPlan } from "./components/unidades/ResumenConPlan";
import { ResumenSinPlan } from "./components/unidades/ResumenSinPlan";
import { SinUnidades } from "./components/unidades/SinUnidades";
import { ReadingView } from "./components/views/ReadingView";
import { currentQuestion, dailyReviews, pendingReviewsToday, progress } from "./mocks/studyData";
import type { ViewId } from "./types";

export default function App() {
  const [view, setView] = useState<ViewId>("summary");
  const [agentes, setAgentes] = useState<EstadoAgentes | null>(null);
  const [unidades, setUnidades] = useState<Unidad[]>([]);
  const [unidadActiva, setUnidadActiva] = useState<string | null>(null);
  /** Modal abierto y el botón del que sale (morph, TEC-09). Sin agente, "+" abre "Conectá un proveedor". */
  const [modal, setModal] = useState<{ tipo: "agregar" | "conectar"; origen: string } | null>(null);
  /** Unidad cuya inicialización se muestra (CU-02); bloquea la navegación hasta que termina. */
  const [inicializando, setInicializando] = useState<string | null>(null);
  const [errorInicio, setErrorInicio] = useState<string | null>(null);
  const barra = useBarraLateral();

  // Pantalla de carga: el backend verifica el agente (HU-01) y lee las unidades de estudio (HU-05).
  useEffect(() => {
    const minimo = new Promise((r) => setTimeout(r, 1200)); // que la animación llegue a verse
    Promise.all([prepararEntorno(), listarUnidades(), minimo]).then(([a, u]) => {
      if (a.status === "error") return setErrorInicio(a.error.tipo === "Io" ? a.error.detalle : a.error.tipo);
      if (u.status === "error") return setErrorInicio(u.error.tipo === "Io" ? u.error.detalle : u.error.tipo);
      setAgentes(a.data);
      setUnidades(u.data);
      setUnidadActiva(u.data[0]?.id ?? null);
    });
  }, []);

  if (errorInicio) return <div className="flex h-full items-center justify-center p-8 text-center text-alert">No se pudo preparar el entorno: {errorInicio}</div>;
  if (!agentes) return <PantallaCarga />;

  const conectado = agentes.conectado != null;
  const irAConfiguracion = () => { setModal(null); setView("settings"); };
  const abrirAgregar = (origen: string) => setModal({ tipo: conectado ? "agregar" : "conectar", origen });
  const cerrarModal = () => setModal(null);
  const abrirUnidad = (id: string) => { setUnidadActiva(id); setView("summary"); };

  const unidad = unidades.find((u) => u.id === unidadActiva) ?? null;
  // El chat pertenece a una unidad de estudio (su conversación); fuera de una unidad no se muestra.
  const enInicializacion = inicializando != null && unidad?.id === inicializando;
  const enUnidad = unidad != null && !enInicializacion && (view === "summary" || view === "reading" || view === "quiz");
  const reemplazar = (u: Unidad) => setUnidades(unidades.map((x) => (x.id === u.id ? u : x)));
  const crumbs = view === "settings" ? ["Configuración"]
    : view === "calendar" ? ["Calendario"]
    : unidad && enInicializacion ? [unidad.nombre, "Plan de estudio"]
    : unidad ? [unidad.nombre, { summary: "Resumen", reading: "Lectura", quiz: "Quiz" }[view]]
    : ["Inicio"];

  return (
    <MotionConfig reducedMotion="user">
    <div className="flex h-full">
      <BotonBarraLateral fija={barra.fija} onAlternar={barra.alternar} onEntrar={barra.entrar} onSalir={barra.salir} />
      {/* Lugar de la barra fija: al ocultarla se achica a 0 y el contenido se agranda. */}
      <motion.div className="relative shrink-0" initial={false} animate={{ width: barra.fija ? 272 : 0 }} transition={resorte}>
      <Sidebar modo={barra.fija ? "fija" : barra.asomada ? "asomada" : "oculta"} onEntrar={barra.entrar} onSalir={barra.salir}
        unidades={unidades} unidadActiva={unidadActiva} view={view} pendingReviews={pendingReviewsToday}
        locked={enInicializacion ? "Navegación bloqueada mientras se arma el plan" : view === "quiz" ? "Navegación bloqueada durante el cuestionario" : null}
        onNavigate={setView} onOpenUnidad={abrirUnidad}
        onAgregarUnidad={abrirAgregar} origenModal={modal?.origen ?? null} onOpenSettings={irAConfiguracion} />
      </motion.div>

      <div className="flex min-w-0 flex-1 flex-col">
        <TopBar debajoDeLosBotones={!barra.fija} crumbs={crumbs} progress={unidad?.tiene_plan ? progress : null} reviews={unidad?.tiene_plan ? dailyReviews : null} />
        <div className="flex min-h-0 flex-1">
          <main className="min-w-0 flex-1 overflow-y-auto px-9 pt-8 pb-10">
            {/* Cada vista o unidad nueva entra con un fundido (TEC-09). */}
            <motion.div key={`${view}-${unidadActiva}-${enInicializacion}`} {...aparecer} className="h-full">
            {view === "summary" && !unidad && <SinUnidades onAgregar={abrirAgregar} origenModal={modal?.origen ?? null} />}
            {view === "summary" && unidad && enInicializacion && (
              <InicializacionView unidad={unidad}
                onListo={(u) => { reemplazar(u); setInicializando(null); }}
                onCancelada={() => setInicializando(null)} />
            )}
            {view === "summary" && unidad && !enInicializacion && (unidad.tiene_plan
              ? <ResumenConPlan unidad={unidad} />
              : <ResumenSinPlan unidad={unidad}
                  origenModal={modal?.origen ?? null}
                  onInicializar={(origen) => (conectado ? setInicializando(unidad.id) : setModal({ tipo: "conectar", origen }))} />)}
            {view === "reading" && <ReadingView onFinish={() => setView("quiz")} />}
            {view === "quiz" && (
              <RequiereAgente conectado={conectado} onIrAConfiguracion={irAConfiguracion} className="min-h-full">
                <QuizView question={currentQuestion} elapsedLabel="0:42" onAnswer={() => setView("summary")} />
              </RequiereAgente>
            )}
            {view === "calendar" && <CalendarioUnidades unidades={unidades} />}
            {view === "settings" && <ConfiguracionView estado={agentes} onCambio={setAgentes} />}
            </motion.div>
          </main>
          {enUnidad && (
            <RequiereAgente conectado={conectado} onIrAConfiguracion={irAConfiguracion} className="flex shrink-0">
              <ChatPanel key={unidad.id} initialMessages={[]} quizActive={view === "quiz"} />
            </RequiereAgente>
          )}
        </div>
      </div>

      <AnimatePresence>
        {modal?.tipo === "agregar" && (
          <AgregarUnidadModal key="agregar" origen={modal.origen} nombresUsados={unidades.map((u) => u.nombre)} onCerrar={cerrarModal}
            onCreada={(nueva) => {
              setUnidades([...unidades, nueva].sort((a, b) => a.nombre.localeCompare(b.nombre, "es", { sensitivity: "base" })));
              setModal(null);
              abrirUnidad(nueva.id);
              setInicializando(nueva.id); // CU-01 p.6: la inicialización arranca sola
            }} />
        )}
        {modal?.tipo === "conectar" && (
          <ModalConectarProveedor key="conectar" origen={modal.origen} onIrAConfiguracion={irAConfiguracion} onCerrar={cerrarModal} />
        )}
      </AnimatePresence>
    </div>
    </MotionConfig>
  );
}
