### Review status: machine-translated, needs native review (2026-11-27)
###
### Glosario para la revisión
### sample = muestra; sample ID = ID de muestra; result = resultado; test = prueba
### rerun = repetición; resend = reenvío; reprocess = reprocesar
### held for review = retenido para revisión; Needs review = Requiere revisión
### machine = equipo; analyzer = analizador; lab app = aplicación del laboratorio
### delivery = entrega; order = orden; record only = solo grabar; hold = retención
### Setup = Configuración; Settings = Ajustes; Overview = Resumen; engine = motor
### Se trata al usuario de «usted». Los nombres de equipos, protocolos y comandos no se traducen.

admin-live-at = En vivo · { $time }

admin-updated-at = Actualizado a las { $time }

admin-resume-updates = Reanudar actualizaciones

admin-language = Idioma

admin-browser-language = Usar el idioma del navegador

admin-count-failed = No se pudieron contar los resultados que siguen esperando de equipos eliminados

admin-activity-lede = Solo IDs de muestra y recuentos. Aquí nunca aparecen nombres de pacientes ni valores de resultados.

admin-orders-lede = Órdenes de la aplicación del laboratorio que Analyte envió a un equipo y lo que el equipo hizo con ellas. Analyte nunca vuelve a enviar una orden por su cuenta.

admin-notes-hidden = Las notas del equipo están ocultas porque el texto libre puede contener datos de pacientes. Cada vez que se muestran, Analyte registra antes quién lo pidió y por qué.

admin-item-lede = Lo que el equipo aceptó y lo que realmente hizo se muestran por separado. Las horas conservan la escritura y la zona horaria propias del equipo; cuando el equipo omite una hora, se conserva la anterior. Los mensajes marcados como rechazados no se aplicaron.

admin-cancelled-lede = Elementos de orden que un equipo canceló por sí mismo. Compruebe cada uno con el laboratorio e informe a la aplicación del laboratorio si una muestra debe procesarse de nuevo.

admin-cancelled-notice = El equipo canceló estas pruebas por sí mismo. Eso no las cancela en la aplicación del laboratorio, no cancela las demás pruebas de la orden y no permite que Analyte envíe nada más; la aplicación del laboratorio no recibe aviso automático. Si hay pendiente una solicitud de cancelación de la aplicación del laboratorio, resuélvala con la respuesta propia de la aplicación del laboratorio: Analyte no cuenta la cancelación del equipo como esa respuesta.

admin-deliveries-lede = Resultados y mensajes de órdenes que Analyte envía a una aplicación del laboratorio, y el estado de cada uno. Cada uno mantiene el mismo número de entrega en cada reintento, para que la aplicación del laboratorio nunca lo registre dos veces.

admin-keeping-lede = Cuánto tiempo conserva Analyte los mensajes recibidos, y las retenciones que conservan los datos elegidos hasta que alguien las libere.

admin-holds-text = Una retención protege los datos de la limpieza hasta que alguien la libera; nunca caduca. Retener una orden también conserva sus mensajes. Cuando Analyte no está seguro de qué va junto, conserva más.

admin-settings-lede = Con qué funciona Analyte, según su archivo del programa y este ordenador. Solo lectura: los equipos y las aplicaciones del laboratorio se cambian en Configuración; todo lo demás, en el archivo del programa.

admin-last-clean-up = Última limpieza

admin-holds = Retenciones

admin-hold-not-saved = Retención no guardada

admin-add-hold = Añadir una retención

admin-release = Liberar

admin-lede = Mensajes y resultados que Analyte conservó pero no pudo procesar por sí mismo. Los elementos permanecen aquí hasta que alguien los resuelve; su historial se conserva.

admin-sign-in = Iniciar sesión

admin-setup-stopped = La configuración no pudo continuar

admin-feed-undated = Hora no registrada

admin-lab-app = Aplicación del laboratorio

admin-nothing-waiting = nada en espera

admin-send-again = Volver a enviar

admin-waiting-to-send = En espera de envío

admin-recording-only = Solo grabar: no se envía nada a una aplicación del laboratorio

admin-open-to-any = Acepta conexiones de cualquier dispositivo

admin-open-to-any-in-line = acepta conexiones de cualquier dispositivo

admin-open-to-any-advice = Cualquier dispositivo de la red del laboratorio que llegue a este puerto puede enviar resultados haciéndose pasar por este equipo. Edite su configuración y elija «Aceptar solo este dispositivo» después de la prueba de conexión.

admin-refused-advice = Solo el equipo debe conectarse a este puerto. Si es el propio equipo, su dirección ha cambiado: añada la nueva dirección en su configuración. Si no, localice ese dispositivo.

admin-any-device = Cualquier dispositivo

admin-not-set-up = Todavía sin configurar

admin-starts-after-restart = Guardado: empieza después de un reinicio

admin-stops-at-restart = Eliminado: se detiene en el reinicio

admin-settings-unreadable = No se pudo leer la configuración de Analyte

admin-add-machine = Añadir un equipo

admin-not-chosen = Todavía sin elegir

admin-not-running = Todavía no está en funcionamiento

admin-in-analyte = En Analyte

admin-connected-by = Conectado mediante

admin-accepts-from = Acepta conexiones de

admin-cable-settings = Ajustes del cable

admin-analyzer-settings = Ajustes del analizador

admin-last-data = Últimos datos

admin-sends-results-to = Envía resultados a

admin-model = Modelo

admin-connection = Conexión

admin-machine = Equipo

admin-open-machine = Abrir el equipo

admin-nothing-received-yet = Todavía no se ha recibido nada

admin-no-machine-running = No hay ningún equipo en funcionamiento

admin-no-machine-set-up = No hay ningún equipo configurado.

admin-poll-title = Solicitud de resultados sin resolver

admin-poll-title-in-line = solicitud de resultados sin resolver

admin-how-read = Cómo se leyó este mensaje

admin-compare-measurements = Comparar mediciones

admin-mark-resolved = Marcar como resuelto

admin-process-again = Procesar de nuevo

admin-marked-resolved = Marcado como resuelto

admin-marked-resolved-in-line = marcado como resuelto

admin-processed-again = Procesado de nuevo

admin-processed-again-in-line = procesado de nuevo

admin-open-item = Abrir el elemento

admin-linked-record = Registro vinculado

admin-as-arrived = Mostrar las partes tal como llegaron

admin-original-message = Mensaje original

admin-show-original = Mostrar el mensaje original

admin-restore-paused = El envío de órdenes está en pausa tras una restauración

admin-restore-advice = Pida a informática que concilie las órdenes con la línea de comandos; hasta entonces no se envía ninguna orden a ningún equipo.

admin-restart-advice = Reiniciar detiene todas las conexiones con los equipos durante unos segundos, y Analyte no confirma nada mientras está detenido. Después del reinicio, vuelva a iniciar sesión.

admin-patient-data = Puede contener datos de pacientes

admin-patient-data-text = No lo incluya en capturas de pantalla ni en solicitudes de soporte. Antes de mostrarlo, Analyte registró quién pidió verlo y por qué.

admin-support = Detalles para soporte

admin-not-recorded = No registrado

admin-nothing-yet = Nada todavía

admin-not-applicable = —

admin-slow-read = Analyte no terminó de leer en 1,5 segundos.

admin-stopped = Detenido en Analyte

admin-stopped-sentence = Analyte dejó de trabajar con este equipo

admin-removed-advice = Después del próximo reinicio, Analyte dejará de conectarse a él; hasta entonces sigue en funcionamiento. Sus resultados, elementos por revisar e historial se conservan y siguen visibles aquí.

admin-set-up-advice = configúrelo: elija su modelo, cómo está conectado y qué aplicación del laboratorio recibe sus resultados, ejecute una prueba de solo escucha y luego guarde y reinicie.

admin-failing-advice = Compruebe que la aplicación del laboratorio está en funcionamiento y que este ordenador puede acceder a ella en su dirección.

admin-keys-apply = Los elementos en espera se envían después de que Analyte se reinicie con las claves.

admin-keys-advice = añada las claves que faltan en la página Aplicaciones del laboratorio o en el entorno del servicio. Los elementos en espera se envían después de que Analyte se reinicie con las claves.

admin-key-needed = Necesaria para que Analyte pueda enviar resultados.

admin-key-unchecked = No se pudo leer el archivo de claves protegido, así que no se puede comprobar esta clave; el motivo está en Detalles para soporte.

admin-nothing-changed = No se cambió nada

admin-restart-now = Reiniciar ahora

admin-first-page = Volver a la primera página

admin-line-key = Clave de la línea

admin-add-or-set-one-up-on-the-setup-page = Añada o configure uno en la página Configuración.

admin-analyte-reads-keeps-a-copy-sends = Analyte · lee · guarda una copia · envía

admin-no-lab-app = Ninguna aplicación del laboratorio

admin-no-running-machine-sends-to-a-lab-app = Ningún equipo en funcionamiento envía a una aplicación del laboratorio.

admin-differences-used-for-this-message = Diferencias usadas para este mensaje

admin-where-this-difference-comes-from = De dónde viene esta diferencia

admin-none-were-used = No se usó ninguna.

admin-this-message-was-read-by-an-older-version-that = Este mensaje lo leyó una versión anterior que no registraba qué diferencias estaban activadas o se usaron; eso no significa que no se usara ninguna.

admin-what-to-do = Qué hacer:

admin-next-page = Página siguiente

admin-reason = Motivo

admin-cancel = Cancelar

admin-reason-optional = Motivo (opcional)

admin-recorded-with-the-view = Se registra con la consulta.

admin-paste-it-from-your-lab-app-team-s-message = Péguela del mensaje del equipo de su aplicación del laboratorio.

admin-replace = Sustituir

admin-back = Atrás

admin-next = Siguiente

admin-welcome = Bienvenido

admin-analyte = · Analyte

admin-main = Principal

admin-analyte-2 = Analyte

admin-engine-running = Motor en funcionamiento

admin-more = Más

admin-signed-in-as = Sesión iniciada como

admin-signed-in = Sesión iniciada

admin-sign-out = Cerrar sesión

admin-signed-in-with-the-admin-key = Sesión iniciada con la clave de administración

admin-newest-at-the-top = Lo más reciente arriba

admin-live = En vivo

admin-pause-updates = Pausar actualizaciones

admin-every-try-of-one-delivery-newest-first-one-line = Cada intento de una entrega, primero el más reciente, una línea por intento

admin-show-all-activity = Mostrar toda la actividad

admin-all-machines = Todos los equipos

admin-show = Mostrar

admin-type = Tipo

admin-today = Hoy ·

admin-show-earlier-activity = Mostrar actividad anterior

admin-read-from-what-analyte-stored-what-is-kept-is = Leído de lo que Analyte guardó; lo que se conserva se define en

admin-this-reading = Esta lectura

admin-differences-switched-on-for-this-machine = Diferencias activadas para este equipo

admin-none-were-switched-on = No había ninguna activada.

admin-switched-on-does-not-mean-used-the-next-card = Activada no significa usada: la tarjeta siguiente indica cuáles se usaron para este mensaje.

admin-their-declarations = Sus declaraciones

admin-not-recorded-by-the-version-that-read-this-message = No lo registró la versión que leyó este mensaje.

admin-result-statuses = Estados de los resultados

admin-no-results = Sin resultados

admin-this-reading-produced-no-results = Esta lectura no produjo resultados.

admin-none-sent = Ninguno enviado

admin-the-references-above-point-to-the-manual-sections-and = Las referencias de arriba remiten a las secciones del manual y a las grabaciones en que se basa cada diferencia. Los bytes originales permanecen en el almacén protegido; para verlos, use Mostrar el mensaje original en un elemento de Requiere revisión.

admin-analyte-is-listening-it-reads-connected-once-the-machine = Analyte está escuchando; indicará Conectado cuando el equipo se conecte. Si sigue así, compruebe los ajustes del host del equipo.

admin-check-the-machine-s-software-version = Compruebe la versión de software del equipo

admin-first-seen = Visto por primera vez

admin-settings-checked-for-this-version = Configuración comprobada para esta versión

admin-accepted-differences-from-the-standard = Diferencias aceptadas respecto al estándar

admin-none-its-settings-switch-on-no-difference-from-the = Ninguna: su configuración no activa ninguna diferencia respecto al estándar.

admin-this-model-does-a-few-things-its-own-way = Este modelo hace algunas cosas a su manera. Su configuración las activa; la lectura de cada mensaje muestra cuáles se usaron.

admin-where-these-differences-come-from = De dónde vienen estas diferencias

admin-recent-messages-received = Mensajes recibidos recientemente

admin-messages-this-machine-sends-are-listed-here-newest-first = Los mensajes que envía este equipo aparecen aquí, primero los más recientes.

admin-how-it-was-read = Cómo se leyó

admin-no-order-was-cancelled-by-a-machine = Ningún equipo canceló ninguna orden

admin-order-items-a-machine-cancels-on-its-own-are = Los elementos de orden que un equipo cancela por sí mismo aparecen aquí.

admin-check-each-order-below-with-the-lab-and-the = Compruebe cada orden de abajo con el laboratorio y la aplicación del laboratorio

admin-sample = Muestra

admin-order = Orden

admin-details = Detalles

admin-send-it-even-if-a-newer-correction-of-this = Enviarlo aunque exista una corrección más reciente de este resultado

admin-this-item = Este elemento

admin-other-items-of-this-order = Otros elementos de esta orden:

admin-the-lab-app-s-copy-of-this-order = La copia de esta orden en la aplicación del laboratorio

admin-messages-from-the-machine-about-this-item = Mensajes del equipo sobre este elemento

admin-no-message-about-this-item = No hay mensajes sobre este elemento

admin-messages-the-machine-sends-about-this-item-are-listed = Los mensajes que el equipo envía sobre este elemento aparecen aquí, primero los más antiguos.

admin-notes-the-machine-sent-as-sent = Notas que envió el equipo, tal como las envió

admin-to-show-the-original-message = para mostrar el mensaje original.

admin-keeping-times = Tiempos de conservación

admin-no-clean-up-has-run-yet = Todavía no se ha ejecutado ninguna limpieza.

admin-no-holds = No hay retenciones

admin-nothing-is-held-now-clean-up-follows-the-keeping = Ahora no hay nada retenido; la limpieza sigue los tiempos de conservación.

admin-hold-a = Qué retener

admin-message = Mensaje

admin-message-number-or-lab-app-order-number = Número de mensaje o número de orden de la aplicación del laboratorio

admin-lab-app-orders-only = Aplicación del laboratorio (solo órdenes)

admin-recorded-with-the-hold-and-the-time = Se registra con la retención y la hora.

admin-i-confirm-this-hold = Confirmo esta retención

admin-save-hold = Guardar retención

admin-sign-in-to-add-or-release-a-hold = Inicie sesión para añadir o liberar una retención

admin-analyte-records-who-places-or-releases-a-hold-so = Analyte registra quién aplica o libera una retención, por lo que necesita una sesión de navegador iniciada.

admin-engine = Motor

admin-running = En funcionamiento

admin-store-limits = Límites del almacén

admin-time-limits = Límites de tiempo

admin-alerts = Alertas

admin-keys = Claves

admin-where-each-is-found-never-its-value = Dónde se encuentra cada una, nunca su valor

admin-arrived = Llegada

admin-item = Elemento

admin-history = Historial

admin-item-2 = · Elemento

admin-why-it-s-here = Por qué está aquí

admin-everything-linked-to-it = Todo lo vinculado

admin-the-original-bytes-are-hidden-because-they-may-contain = Los bytes originales están ocultos porque pueden contener datos de pacientes. Cada vez que se muestran, Analyte registra antes quién lo pidió y por qué.

admin-tube-id = ID del tubo

admin-tube-id-missing = Falta el ID del tubo

admin-analyzer-status = Estado del analizador

admin-source-fields-and-receipt-id = Campos de origen e ID de recepción

admin-this-looks-like-the-same-result-now-with-tube = Parece el mismo resultado, ahora con ID del tubo

admin-resolve-the-held-item = . ¿Resolver el elemento retenido?

admin-choose-resend-to-record-a-duplicate-without-sending-another = Elija reenvío para registrar un duplicado sin enviar otro resultado. Elija repetición para enviar una nueva medición a la aplicación del laboratorio.

admin-choose-correction-to-replace = Elija corrección cuando el valor retenido sustituya al anterior: la aplicación del laboratorio lo recibe como la siguiente revisión del mismo resultado.

admin-held-measurement = Medición retenida

admin-later-measurement = Medición posterior

admin-earlier-measurement = Medición anterior

admin-resolve-held-item = Resolver el elemento retenido

admin-this-is-a-resend = Es un reenvío

admin-this-is-a-rerun = Es una repetición

admin-this-is-a-correction = Es una corrección

admin-replace-the-earlier-value = ¿Sustituir el valor anterior en la aplicación del laboratorio?

admin-correction-dialog-text = La aplicación del laboratorio recibe el resultado retenido como la siguiente revisión del resultado anterior y sustituye el valor anterior. El resultado anterior y ambos mensajes se mantienen en Analyte tal como se recibieron. Se registran su nombre, la hora y el motivo.

admin-earlier-value = Valor anterior

admin-new-value = Valor nuevo

admin-send-as-correction = Enviar como corrección

admin-help-what-each-choice-means = Qué significa cada opción

admin-help-three-cases = Un resultado puede volver por tres motivos:

admin-help-case-resend = Reenvío

admin-help-case-resend-text = El equipo envió de nuevo el mismo resultado.

admin-help-case-rerun = Repetición

admin-help-case-rerun-text = La misma muestra y la misma prueba se midieron de nuevo.

admin-help-case-correction = Corrección

admin-help-case-correction-text = El equipo cambió un resultado que ya había enviado.

admin-help-correction-note = Una corrección que el equipo marca como tal va sola a la aplicación del laboratorio, como nueva revisión del resultado, salvo que el equipo esté en «Preguntarme siempre». Si el equipo cambió un resultado sin marcarlo, espera aquí. Compruebe en el equipo qué valor es el correcto antes de elegir; elija «Es una corrección» solo si el valor nuevo sustituye al anterior. Sin datos documentados que permitan distinguir las mediciones, cada resultado posterior de la misma muestra y prueba espera aquí, aunque el equipo lo marque como corrección. El primer resultado puede enviarse a la aplicación del laboratorio si cumple los requisitos.

admin-help-buttons = Qué hace cada botón:

admin-help-resend-does = Registra el resultado retenido como el mismo resultado que el anterior. No se envía nada nuevo a la aplicación del laboratorio.

admin-help-rerun-does = Envía una vez el resultado retenido a la aplicación del laboratorio, como resultado nuevo. El resultado anterior se mantiene; la aplicación del laboratorio decide qué valor informar.

admin-help-correction-does = Envía una vez el resultado retenido a la aplicación del laboratorio, como la siguiente revisión del resultado anterior, para que la aplicación del laboratorio sustituya el valor anterior. Analyte le pide confirmarlo antes. Ambos mensajes se mantienen tal como se recibieron.

admin-help-resolve-held-does = Se ofrece cuando un resultado retenido sin ID de muestra coincide con un mensaje posterior del mismo equipo que sí lo tiene. Cuenta el mensaje posterior y no se envía nada más.

admin-help-process-again-does = Vuelve a leer el mensaje original con los ajustes actuales y guarda la lectura como una versión nueva; la lectura anterior se conserva. Si ahora el mensaje se lee bien, el elemento queda resuelto y sus resultados van a la aplicación del laboratorio como siempre. Si no, el elemento sigue abierto.

admin-help-send-again-does = Vuelve a poner en cola la misma entrega para la aplicación del laboratorio, sin cambios y con el mismo ID. El elemento sigue abierto hasta que alguien lo marque como resuelto.

admin-help-mark-resolved-does = Registra que alguien revisó el elemento. No se envía nada a ningún equipo ni a la aplicación del laboratorio. El elemento pasa a Resueltos y queda en el historial.

admin-help-audited = Cada opción pide un motivo y registra quién la tomó y cuándo. El mensaje original nunca se cambia.

admin-help-left-alone = Un elemento sobre el que nadie decide se queda aquí. Analyte nunca lo envía ni lo borra por sí solo.

admin-help-notices = Si los avisos de Requiere revisión están activados para una aplicación del laboratorio, esa aplicación muestra los elementos pendientes de revisión y recibe un aviso de cierre cuando cada uno se resuelve. El personal toma la decisión en Analyte.

admin-left-every-byte-exactly-in-hex-right-the-same = Izquierda: cada byte exactamente, en hexadecimal. Derecha: los mismos bytes como texto; los bytes que no son letras o signos simples se muestran como puntos.

admin-sign-in-to-analyte = Iniciar sesión en Analyte

admin-use-the-admin-key-of-analyte-on-this-pc = Use la clave de administración de Analyte en este ordenador.

admin-admin-key = Clave de administración

admin-sign-in-with-windows = Iniciar sesión con Windows

admin-the-key-is-in-the-file = La clave está en el archivo

admin-admin-token = admin-token

admin-in-analyte-s-data-folder-on-this-pc-ask = de la carpeta de datos de Analyte en este ordenador. Pídala a informática si no la tiene.

admin-engine-running-it-keeps-running-when-you-sign-out = Motor en funcionamiento · sigue funcionando cuando usted cierra la sesión

admin-restart-to-apply = Reiniciar para aplicar

admin-lab-app-2 = Aplicación del laboratorio { $destination }

admin-removed-machine = Equipo eliminado { $machines }

admin-removed-machines = Equipos eliminados { $machines }

admin-of-them-need-someone-to-act-on-the-deliveries = { " " }{ $held } de ellos requieren que alguien actúe en la página Entregas (en pausa, rechazados o en conflicto).

admin-kept-and-never-deleted = { $from }: { $items } { admin-kept-item-agreement }.{ $held }

admin-still-being-delivered-to-lab-app = { $from }: { $items } todavía en entrega a la aplicación del laboratorio { $destination }.{ $held }

admin-and-possibly-more = { " y posiblemente más" }

admin-messages-from-machines-deliveries-to-lab-apps-orders-and = Los mensajes de los equipos, las entregas a las aplicaciones del laboratorio, las órdenes y los cambios aparecen aquí cuando Analyte los guarda.

admin-all = Todo

admin-results = Resultados

admin-orders = Órdenes

admin-problems = Problemas

admin-changes = Cambios

admin-no-earlier-activity = No hay actividad anterior

admin-this-page-is-past-the-oldest-line-analyte-keeps = Esta página es anterior a la línea más antigua que conserva Analyte.

admin-back-to-the-newest = Volver a lo más reciente

admin-no-tries-kept = No se conservan intentos

admin-analyte-keeps-no-try-of-this-delivery = Analyte no conserva ningún intento de esta entrega.

admin-nothing-for-this-filter = Nada para este filtro

admin-no-stored-activity-matches-this-machine-and-type = Ninguna actividad guardada coincide con este equipo y este tipo.

admin-no-activity-yet = Todavía no hay actividad

admin-expected-the-position-of-a-line-as-at-source = se esperaba la posición de una línea, como at.source.key

admin-reading = lectura { $version }

admin-message-2 = Mensaje: { $id }

admin-reading-2 = Lectura: { $version }

admin-read-by = Leído por: { $driver }

admin-settings-version = Versión de la configuración: { $digest }

admin-incomplete-record-reason-as-stored = Registro incompleto, motivo tal como se guardó: { $reason }

admin-reason-as-stored = Motivo tal como se guardó: { $reason }

admin-record-field = Registro { $record }, campo { $field }

admin-coordinates-spans = Coordenadas: { $coordinates }; tramos: { $spans }

admin-marked-final-because-the-manual-says-so-not-because = Marcado como final porque así lo indica el manual, no porque el equipo enviara un estado final

admin-reading-3 = Lectura

admin-read-by-2 = Leído por

admin-settings-label = Etiqueta de la configuración

admin-settings-version-2 = Versión de la configuración

admin-not-sent-to-the-lab-app-the-record-of = No enviado a la aplicación del laboratorio: el registro de las diferencias usadas está incompleto

admin-this-message-could-not-be-read = No se pudo leer este mensaje

admin-earlier-reading = Lectura anterior

admin-next-reading = Lectura siguiente

admin-as-received = Tal como se recibió

admin-read-as = Leído como

admin-standard = Estándar

admin-where-in-the-message = Dónde está en el mensaje

admin-it-waits-on-the-needs-review-page-instead-of = Espera en la página Requiere revisión en lugar de ir a la aplicación del laboratorio.

admin-production-mode-supplied-by-the-machine-definition = Modo de producción proporcionado por la definición del equipo

admin-the-received-astm-header-had-an-empty-processing-id = La cabecera ASTM recibida tenía vacío el ID de procesamiento.

admin-accepted-on-purpose-values-are-kept-exactly-as-received = Aceptado a propósito: los valores se conservan exactamente como se recibieron

admin-the-newest-messages-are-listed-older-ones-stay-stored = Se muestran los { $RECENT } mensajes más recientes; los anteriores siguen guardados.

admin-machine-2 = Equipo: { $id }

admin-message-received = Mensaje { $id } recibido { $received-at }

admin-is-removed-from-analyte-s-settings = { $id } se eliminó de la configuración de Analyte

admin-machines-set-up-or-removed-since-analyte-started-may = Es posible que aquí falten equipos configurados o eliminados desde que se inició Analyte.

admin-no-machine-is-set-up-yet = Todavía no hay ningún equipo configurado

admin-add-one-then-set-it-up-step-by-step = Añada uno y luego configúrelo paso a paso: su modelo, su conexión, una prueba de solo escucha y el guardado.

admin-no-more-machines = No hay más equipos

admin-this-page-is-past-the-end-of-the-list = Esta página está más allá del final de la lista.

admin-whether-this-machine-is-still-set-up-is-not = En este momento no se sabe si este equipo sigue configurado.

admin-removed-from-analyte-s-settings = Eliminado de la configuración de Analyte

admin-shown-after-analyte-restarts = Se muestra después de reiniciar Analyte

admin-set-it-up = Configurarlo

admin-repeated-results = Resultados repetidos

admin-handled-automatically-a-resend-is-kept-once-a-correction = Se tratan automáticamente: un reenvío se conserva una vez, una corrección es una nueva revisión

admin-always-ask-me-every-repeat-waits-in-needs-review = Preguntarme siempre: cada repetición espera en Requiere revisión

admin-recorded = Grabado

admin-stopped-2 = Detenido

admin-test-connection = Probar la conexión

admin-edit-setup = Editar la configuración

admin-no-reading-stored = no hay ninguna lectura guardada

admin-in-needs-review = En Requiere revisión

admin-machine-removed = Equipo eliminado

admin-since = Desde

admin-sends-to = Envía a

admin-time = Hora

admin-status-sent-by-the-machine = Estado enviado por el equipo

admin-shown-as = Se muestra como

admin-this-machine-has-no-software-warning-you-can-confirm = Este equipo no tiene ningún aviso de software que usted pueda confirmar.

admin-the-lab-app-s-copy-says = La copia de la aplicación del laboratorio indica: { $state }

admin-lab-app-order-version-sent-machine-order-item = Aplicación del laboratorio { $destination } · versión de la orden { $version } enviada · orden de equipo { $id }, elemento { $index }

admin-order-item = Orden { $number }, elemento { $index }

admin-order-2 = Orden { $number }

admin-message-receipt-reading = Mensaje { $message } · recepción { $receipt }, lectura { $version }

admin-receipt-reading = Recepción { $receipt }, lectura { $interpretation }

admin-recorded-2 = Registrado { $shown }{ $else }

admin-the-same-version-that-was-sent = { $version }: la misma versión que se envió

admin-a-different-version-from-the-one-sent-so-its = { $version }: una versión distinta de la enviada, así que sus pruebas no son las que recibió el equipo

admin-the-lab-app-s-copy-cannot-be-read-so = No se puede leer la copia de la aplicación del laboratorio, así que no se muestra su versión. Detalles para soporte: { $error }

admin-from-the-machine-hidden = { $notes } del equipo, ocultas

admin-message-received-2 = Mensaje recibido { $now }

admin-cancelled-by-the-machine-recorded = { "Cancelado por el equipo · registrado " }

admin-the-lab-app-s-copy-cannot-be-read = No se puede leer la copia de la aplicación del laboratorio.

admin-no-copy-of-this-order-from-the-lab-app = No se conserva ninguna copia de esta orden de la aplicación del laboratorio.

admin-not-known = desconocido

admin-this-form-is-not-one-analyte-sent-for-this = Este formulario no es uno que Analyte enviara para esta página. Vuelva a abrir la orden y repita lo que hizo.

admin-show-the-notes = Mostrar las notas

admin-order-status = Estado de la orden

admin-order-version-sent = Versión de la orden enviada

admin-tests-sent = Pruebas enviadas

admin-last-change = Último cambio

admin-status = Estado

admin-what-the-machine-reports = Lo que indica el equipo

admin-tests = Pruebas

admin-not-recorded-older-data = No registrado (datos anteriores)

admin-order-number-on-the-machine = Número de orden en el equipo

admin-last-note = Última nota

admin-cancelled-in-the-lab-app = Cancelada en la aplicación del laboratorio

admin-kept-until = Se conserva hasta

admin-its-version = Su versión

admin-recorded-by-analyte = Registrado por Analyte

admin-outcome = Desenlace

admin-results-came-with-it = Llegaron resultados con él

admin-not-sent-the-earlier-expected-time-is-kept = No enviada; se conserva la hora prevista anterior

admin-sent-as-empty-cleared-by-the-machine = Enviada vacía (borrada por el equipo)

admin-not-sent = no enviado

admin-expected-ready-time-as-sent = Hora prevista de finalización, tal como se envió

admin-message-time-and-zone = Hora y zona del mensaje

admin-event-time-as-sent = Hora del evento, tal como se envió

admin-delivery = Entrega { $id } · { $state }

admin-analyte-sends-it-to-lab-app-again-unchanged-and = Analyte la vuelve a enviar a la aplicación del laboratorio { $destination }, sin cambios y con el mismo número de entrega. Su estado actual: { $word }. Si la aplicación del laboratorio ya la tiene, trata la repetición como hecha. Analyte vuelve a comprobar que se puede enviar cuando usted confirma.

admin-it-goes-to-the-lab-app-unchanged-with-the = Va a la aplicación del laboratorio sin cambios, con el mismo número de entrega, para que la aplicación del laboratorio trate una repetición como hecha.

admin-not-delivered = No entregada

admin-no-more-deliveries = No hay más entregas

admin-this-page-is-past-the-last-delivery = Esta página está más allá de la última entrega.

admin-no-deliveries-yet = Todavía no hay entregas

admin-results-and-order-messages-analyte-sends-to-a-lab = Los resultados y mensajes de órdenes que Analyte envía a una aplicación del laboratorio aparecen aquí.

admin-nothing-waits-for-a-lab-app = Nada espera a una aplicación del laboratorio

admin-every-delivery-listed-was-accepted-by-its-lab-app = Cada entrega de la lista fue aceptada por su aplicación del laboratorio.

admin-show-all-deliveries = Mostrar todas las entregas

admin-order-message = Mensaje de orden

admin-needs-review-notice = Aviso de Requiere revisión

admin-send-this-delivery-again = ¿Volver a enviar esta entrega?

admin-for-example-the-lab-app-team-asked-for-it = Por ejemplo: el equipo de la aplicación del laboratorio la volvió a pedir

admin-required-up-to-256-characters-recorded-with-the-action = Obligatorio, hasta 256 caracteres. Se registra con la acción y la hora.

admin-queued-to-send-again = En cola para volver a enviarse

admin-the-delivery-is-queued-to-send-again = La entrega está en cola para volver a enviarse

admin-lab-app-order-version-sent-machine-order = Aplicación del laboratorio { $destination } · versión de la orden { $version } enviada · orden de equipo { $id }

admin-unknown = Desconocido

admin-cancelled = Cancelada

admin-cancelled-in-line = cancelada

admin-no-more-orders = No hay más órdenes

admin-this-page-is-past-the-last-order = Esta página está más allá de la última orden.

admin-no-orders-yet = Todavía no hay órdenes

admin-orders-analyte-sends-from-a-lab-app-to-a = Las órdenes que Analyte envía de una aplicación del laboratorio a un equipo aparecen aquí.

admin-no-order-with-an-unknown-outcome = No hay ninguna orden con desenlace desconocido

admin-every-order-sent-to-a-machine-has-a-known = Cada orden enviada a un equipo tiene un desenlace conocido.

admin-show-all-orders = Mostrar todas las órdenes

admin-no-cancelled-order = No hay ninguna orden cancelada

admin-no-order-was-cancelled-by-the-lab-app-and = Ninguna orden fue cancelada por la aplicación del laboratorio y confirmada por su equipo.

admin-review = Revisar

admin-the-machine-cancelled-part-of-this-order = El equipo canceló parte de esta orden

admin-action = Acción

admin-queued = En cola

admin-from = De

admin-to = A

admin-deleted-after-the-lab-app-last-confirmed-it = Se elimina { $days } después de la última confirmación de la aplicación del laboratorio

admin-message-from-received = Mensaje de { $machine } · recibido{ " " }

admin-order-from-lab-app = Orden { $order } de la aplicación del laboratorio { $destination }

admin-set-by = Aplicada por { $actor }

admin-order-lab-app = Orden { $order } · aplicación del laboratorio { $destination }

admin-clean-up-may-delete-it-once-its-keeping-time = { $plain }: la limpieza puede eliminarlo una vez pasado su tiempo de conservación. El historial de la retención se conserva.

admin-oldest-message-kept = Mensaje más antiguo conservado

admin-ran = Ejecutada

admin-messages-checked = Mensajes comprobados

admin-messages-deleted = Mensajes eliminados

admin-orders-deleted = Órdenes eliminadas

admin-paused = En pausa

admin-failed = Fallida

admin-purge-failed = La depuración falló

admin-a-message-no-longer-listed = Un mensaje que ya no aparece en la lista

admin-until-released = hasta que se libere

admin-who-placed-it-is-not-in-the-history-until = Quién la aplicó no figura en el historial · hasta que se libere

admin-release-this-hold = ¿Liberar esta retención?

admin-for-example-the-audit-is-finished = Por ejemplo: la auditoría ha terminado

admin-required-up-to-256-characters-recorded-with-the-time = Obligatorio, hasta 256 caracteres. Se registra con la hora.

admin-tick-the-confirmation-box-and-make-sure-you-are = Marque la casilla de confirmación, asegúrese de haber iniciado sesión y vuelva a intentarlo.

admin-authenticated-session-valid-form-and-confirmation-required = se requiere una sesión autenticada, un formulario válido y la confirmación

admin-hold-released = Retención liberada

admin-hold-saved = Retención guardada

admin-the-hold-is-released = La retención se ha liberado

admin-the-hold-is-saved = La retención se ha guardado

admin-your-session-and-reason-are-recorded-with-it = Su sesión y su motivo se registran con ella.

admin-lab-apps = Aplicaciones del laboratorio: { $why }

admin-of = { $open } de { $machines }

admin-the-lab-apps-settings-could-not-be-read-so = No se pudo leer la configuración de las aplicaciones del laboratorio, así que sus claves no aparecen

admin-analyte-version = Versión de Analyte

admin-machine-links-open = Enlaces de equipos abiertos

admin-admin-pages = Páginas de administración

admin-reachable-from-this-pc-only = Accesible solo desde este ordenador

admin-program-file = Archivo del programa

admin-data-folder = Carpeta de datos

admin-times-on-these-pages = Horas en estas páginas

admin-windows-sign-in = Inicio de sesión de Windows

admin-disk-space-kept-free = Espacio en disco que se mantiene libre

admin-largest-database = Base de datos más grande

admin-largest-message-or-record = Mensaje o registro más grande

admin-wait-for-a-busy-store = Espera si el almacén está ocupado

admin-store-start-limit = Límite de inicio del almacén

admin-shutdown-limit = Límite de apagado

admin-page-reads = Lecturas de páginas

admin-page-requests = Solicitudes de páginas

admin-setup-changes = Cambios de configuración

admin-checked-every = Comprobado cada

admin-alert-targets = Destinos de alertas

admin-none-set-up-alerts-show-on-these-pages-only = Ninguno configurado; las alertas solo se muestran en estas páginas

admin-reminder-every = Recordatorio cada

admin-wait-for-an-answer = Espera de respuesta

admin-tries-per-alert = Intentos por alerta

admin-in-the-file-admin-token-in-the-data-folder = En el archivo admin-token de la carpeta de datos

admin-read-the-reason-above-and-open-the-item-for = Lea el motivo de arriba y abra el elemento para ver sus registros vinculados. Si no está claro qué hacer, facilite el número del elemento a soporte.

admin-the-machine-sent-a-result-without-a-test-code = El equipo envió un resultado sin código de prueba. Compruebe la configuración del equipo y dónde lee el código la definición de este equipo, y luego use Procesar de nuevo.

admin-the-value-does-not-fit-the-kind-this-machine = El valor no corresponde al tipo que la definición de este equipo espera para este código de prueba. Compruebe esa expectativa y la configuración del equipo, y luego use Procesar de nuevo.

admin-the-message-has-no-sample-id-check-how-the = El mensaje no tiene ID de muestra. Compruebe cómo envía el equipo los IDs de muestra; una vez corregida su configuración, use Procesar de nuevo.

admin-check-this-machine-s-definition-and-settings-against-the = Compare la definición y la configuración de este equipo con el motivo de arriba y luego use Procesar de nuevo.

admin-check-the-machine-s-settings-on-the-setup-page = Compare la configuración del equipo en la página Configuración (modelo del equipo y conexión) con el motivo de arriba y luego use Procesar de nuevo.

admin-compare-this-result-with-the-earlier-results-for-the = Compare este resultado con los resultados anteriores de la misma muestra en el equipo. Si un ajuste causó la discrepancia, corríjalo y luego use Procesar de nuevo.

admin-the-machine-stopped-part-way-through-sending-check-the = El equipo se detuvo a mitad del envío. Compruebe el cable o la red y haga que el equipo vuelva a enviar los resultados; luego use Procesar de nuevo aquí.

admin-the-lab-app-already-holds-different-content-for-this = La aplicación del laboratorio ya tiene un contenido distinto para esta entrega; Analyte no la vuelve a enviar por su cuenta. Compruebe la entrega en la aplicación del laboratorio y resuélvala allí; luego use Marcar como resuelto.

admin-the-lab-app-sent-an-older-or-changed-copy = La aplicación del laboratorio envió una copia anterior o modificada de una orden que Analyte ya tiene; Analyte conservó su copia. Corrija la orden en la aplicación del laboratorio y luego use Marcar como resuelto.

admin-the-lab-app-cancelled-tests-the-machine-has-already = La aplicación del laboratorio canceló pruebas de las que el equipo ya informó; Analyte no envía nada más al equipo. Compruebe ambas cosas en el equipo y en la aplicación del laboratorio, y luego use Marcar como resuelto.

admin-analyte-starts-no-other-exchange-with-this-machine-until = Analyte no inicia ningún otro intercambio con este equipo hasta que se resuelva este elemento. Compruebe en el equipo si este terminó y luego use Marcar como resuelto.

admin-analyte-did-not-send-the-lab-app-this-order = Analyte no envió a la aplicación del laboratorio el cambio de esta orden, porque la orden es anterior al modelo de equipo que Analyte indica ahora en cada evento. Comunique al equipo de la aplicación del laboratorio el estado de la orden que se muestra aquí y luego use Marcar como resuelto.

admin-test-or-unit-not-mapped = Prueba o unidad sin asignar

admin-test-or-unit-not-mapped-in-line = prueba o unidad sin asignar

admin-could-not-read-message = No se pudo leer el mensaje

admin-could-not-read-message-in-line = no se pudo leer el mensaje

admin-result-could-not-be-matched-to-earlier-results = No se pudo asociar el resultado con resultados anteriores

admin-result-could-not-be-matched-to-earlier-results-in-line = no se pudo asociar el resultado con resultados anteriores

admin-message-from-the-machine-was-incomplete = El mensaje del equipo estaba incompleto

admin-message-from-the-machine-was-incomplete-in-line = el mensaje del equipo estaba incompleto

admin-lab-app-rejected-a-delivery = La aplicación del laboratorio rechazó una entrega

admin-lab-app-rejected-a-delivery-in-line = la aplicación del laboratorio rechazó una entrega

admin-lab-app-reported-a-conflicting-delivery = La aplicación del laboratorio informó de una entrega en conflicto

admin-lab-app-reported-a-conflicting-delivery-in-line = la aplicación del laboratorio informó de una entrega en conflicto

admin-order-from-the-lab-app-was-refused = Se rechazó una orden de la aplicación del laboratorio

admin-order-from-the-lab-app-was-refused-in-line = se rechazó una orden de la aplicación del laboratorio

admin-cancel-conflicts-with-what-the-machine-reported = La cancelación entra en conflicto con lo que informó el equipo

admin-cancel-conflicts-with-what-the-machine-reported-in-line = la cancelación entra en conflicto con lo que informó el equipo

admin-order-event-could-not-name-its-machine-model = El evento de la orden no pudo indicar su modelo de equipo

admin-order-event-could-not-name-its-machine-model-in-line = el evento de la orden no pudo indicar su modelo de equipo

admin-settle-the-problem-described-above-with-the-lab-app = Resuelva el problema descrito arriba con el equipo de la aplicación del laboratorio y luego use Volver a enviar.

admin-the-item-leaves-the-open-list-and-stays-under = El elemento sale de la lista de abiertos y queda en Resueltos con su historial. No se elimina nada ni se envía nada a ningún equipo ni a la aplicación del laboratorio.

admin-analyte-reads-the-original-message-again-with-the-current = Analyte vuelve a leer el mensaje original con la configuración actual. La lectura anterior se conserva y se añade una nueva; los resultados corregidos siguen las reglas habituales de corrección. No se envía nada al equipo.

admin-item-is-marked-resolved = El elemento { $id } está marcado como resuelto

admin-it-moved-to-resolved-and-keeps-its-history-nothing = Pasó a Resueltos y conserva su historial. No se envió nada a ningún equipo ni a la aplicación del laboratorio.

admin-reading-was-recorded = Se registró la lectura { $version }

admin-what-happened-the-earlier-reading-is-kept = Qué ocurrió: { $outcomes }. La lectura anterior se conserva.

admin-mark-as-resolved = ¿Marcar como resuelto?

admin-for-example-settled-with-the-lab-app-team = Por ejemplo: resuelto con el equipo de la aplicación del laboratorio

admin-process-this-message-again = ¿Procesar este mensaje de nuevo?

admin-for-example-machine-definition-corrected = Por ejemplo: definición del equipo corregida

admin-required-up-to-256-characters-recorded-in-the-history = Obligatorio, hasta 256 caracteres. Se registra en el historial con la hora.

admin-no-eligible-measurement-comparison-is-available = No hay ninguna comparación de mediciones aplicable.

admin-the-retained-results-could-not-be-displayed = No se pudieron mostrar los resultados retenidos.

admin-when-analyte-cannot-handle-a-message-or-result-on = Cuando Analyte no puede tratar por sí mismo un mensaje o un resultado, lo conserva aquí con lo que hay que hacer a continuación.

admin-when-someone-resolves-this-item-or-processes-it-again = Cuando alguien resuelva este elemento o lo procese de nuevo, aquí aparecerán la hora, la acción y el motivo.

admin-linked-records-to-of = Registros vinculados { $saturating-add } a { $end } de { $total }.

admin-linked-record-2 = Registro vinculado { $number }

admin-arrived-from = Llegó de { $machine }

admin-category-as-stored = Categoría tal como se guardó: { $kind }

admin-linked-record-3 = Registro vinculado: { $target }

admin-recorded-at-unix-by = Registrado en Unix { $time }: { $action } por { $actor }

admin-resolution-as-stored = Resolución tal como se guardó: { $stored }

admin-resolved-today = Resuelto hoy

admin-open = Abiertos

admin-resolved = Resueltos

admin-resolved-in-line = resueltos

admin-no-more-items = No hay más elementos

admin-this-page-is-past-the-last-item = Esta página está más allá del último elemento.

admin-nothing-needs-review = Nada requiere revisión.

admin-see-resolved-items = Ver elementos resueltos

admin-no-resolved-items-yet = Todavía no hay elementos resueltos.

admin-items-marked-resolved-or-processed-again-move-here-and = Los elementos marcados como resueltos o procesados de nuevo pasan aquí y conservan su historial.

admin-see-open-items = Ver elementos abiertos

admin-resolved-how-it-was-resolved-could-not-be-read = Resuelto; no se pudo leer cómo se resolvió

admin-older-entries-are-kept-but-not-shown-here = Las entradas anteriores se conservan, pero no se muestran aquí.

admin-item-to-review = Elemento por revisar

admin-none-recorded = Ninguno registrado

admin-removed-by-data-keeping = Eliminado por la conservación de datos

admin-not-a-stored-message-its-id-is-under-details = No es un mensaje guardado; su ID está en Detalles para soporte

admin-show-the-message-as-stored = Mostrar el mensaje tal como se guardó

admin-message-removed-by-data-keeping = Mensaje eliminado por la conservación de datos

admin-analyte-stored-the-message = Analyte guardó el mensaje

admin-how-it-was-resolved-could-not-be-read-the = No se pudo leer cómo se resolvió; el registro guardado está en Detalles para soporte.

admin-source-cursor-offset = Origen: { $source }, cursor { $after }, desplazamiento { $offset }

admin-view-recorded-for = Consulta registrada para: { $actor }

admin-the-message-as-stored = El mensaje tal como se guardó

admin-the-pieces-as-they-arrived-from-the-machine = Las partes tal como llegaron del equipo

admin-show-the-next-part = Mostrar la parte siguiente

admin-admin-connection-lifetime-exceeded = se superó la duración máxima de la conexión de administración

admin-its-words-could-not-be-read-within-bytes = no se pudo leer su texto dentro de { $PLAIN-LIMIT } bytes: { $error }

admin-csrf-session-required = se requiere una sesión CSRF

admin-csrf-token-invalid-or-missing = token CSRF no válido o ausente

admin-sign-in-page-failed = falló la página de inicio de sesión: { $render }

admin-this-is-not-the-admin-key-check-it-and = Esta no es la clave de administración. Compruébela y vuelva a intentarlo.

admin-analyte-could-not-read-the-form-enter-the-key = Analyte no pudo leer el formulario. Vuelva a introducir la clave.

admin-windows-sign-in-did-not-work = El inicio de sesión con Windows no funcionó

admin-the-form-was-sent-without-a-signed-in-session = El formulario se envió sin una sesión iniciada. Inicie sesión, vuelva a abrir la página y repita lo que hizo.

admin-your-windows-account-is-not-allowed-to-use-analyte = Su cuenta de Windows no tiene permiso para usar Analyte. Pida a un administrador que la añada al grupo de usuarios de Analyte, o inicie sesión con la clave de administración.

admin-the-analyte-app-asked-in-a-way-this-engine = La aplicación Analyte hizo una solicitud que este motor no entiende. Inicie sesión con la clave de administración y pida a informática que actualice la aplicación.

admin-windows-could-not-say-which-account-is-asking-sign = Windows no pudo indicar qué cuenta lo solicita. Inicie sesión con la clave de administración.

admin-windows-sign-in-is-not-available-right-now-try = El inicio de sesión con Windows no está disponible en este momento. Vuelva a intentarlo dentro de un momento o inicie sesión con la clave de administración.

admin-this-sign-in-has-expired = Este inicio de sesión ha caducado

admin-a-windows-sign-in-works-once-within-20-seconds = Un inicio de sesión con Windows funciona una sola vez, en un plazo de 20 segundos. Vuelva a abrir la aplicación Analyte o inicie sesión con la clave de administración.

admin-windows-sign-in-works-in-the-analyte-app = El inicio de sesión con Windows funciona en la aplicación Analyte

admin-in-a-browser-sign-in-with-the-admin-key = En un navegador, inicie sesión con la clave de administración.

admin-the-sign-in-page-could-not-be-shown-give = No se pudo mostrar la página de inicio de sesión. Facilite a soporte los detalles de abajo.

admin-overview = Resumen

admin-activity = Actividad

admin-needs-review = Requiere revisión

admin-machines = Equipos

admin-lab-apps-2 = Aplicaciones del laboratorio

admin-setup = Configuración

admin-machine-orders = Órdenes de equipo

admin-cancelled-by-machine = Canceladas por el equipo

admin-deliveries = Entregas

admin-data-keeping = Conservación de datos

admin-settings = Ajustes

admin-back-to-overview = Volver a Resumen

admin-back-to-activity = Volver a Actividad

admin-back-to-needs-review = Volver a Requiere revisión

admin-back-to-machines = Volver a Equipos

admin-back-to-lab-apps = Volver a Aplicaciones del laboratorio

admin-back-to-setup = Volver a Configuración

admin-back-to-machine-orders = Volver a Órdenes de equipo

admin-back-to-cancelled-by-machine = Volver a Canceladas por el equipo

admin-back-to-deliveries = Volver a Entregas

admin-back-to-data-keeping = Volver a Conservación de datos

admin-back-to-settings = Volver a Ajustes

admin-good = Correcto

admin-problem = Problema

admin-note = Nota

admin-is-not-allowed-at-this-address = { $method } no está permitido en esta dirección

admin-details-for-support-the-page-failed-too = { $title }{ "\u000A" }{ "\u000A" }{ $text }{ "\u000A" }{ "\u000A" }Detalles para soporte: { $detail }; la página también falló: { $render }

admin-go-to-overview = Ir a Resumen

admin-try-again = Volver a intentarlo

admin-page-not-found = Página no encontrada

admin-analyte-has-no-page-at-this-address-check-the = Analyte no tiene ninguna página en esta dirección. Compruebe la dirección o vaya a Resumen.

admin-file-not-found = Archivo no encontrado

admin-analyte-has-no-file-at-this-address = Analyte no tiene ningún archivo en esta dirección.

admin-this-cannot-be-done-here = Esto no se puede hacer aquí

admin-analyte-does-not-take-this-kind-of-request-at = Analyte no acepta este tipo de solicitud en esta dirección. No se cambió nada.

admin-this-could-not-be-read = No se pudo leer

admin-analyte-could-not-read-the-address-or-the-form = Analyte no pudo leer la dirección ni el formulario que se le envió. No se cambió nada. Vuelva atrás e inténtelo de nuevo.

admin-this-form-has-expired = Este formulario ha caducado

admin-go-back-reload-the-page-and-try-again-nothing = Vuelva atrás, recargue la página e inténtelo de nuevo. No se cambió nada.

admin-too-much-text = Demasiado texto

admin-the-form-holds-more-text-than-analyte-accepts-shorten = El formulario contiene más texto del que acepta Analyte. Acorte lo que escribió e inténtelo de nuevo.

admin-this-took-too-long = Esto tardó demasiado

admin-analyte-did-not-finish-in-time-check-the-page = Analyte no terminó a tiempo. Compruebe la página antes de volver a intentarlo: es posible que una acción ya se haya guardado.

admin-analyte-needs-a-restart = Analyte necesita reiniciarse

admin-analyte-cannot-check-browser-sessions-any-more-restart-analyte = Analyte ya no puede comprobar las sesiones del navegador. Reinicie Analyte y vuelva a iniciar sesión.

admin-you-cannot-sign-in-right-now = No puede iniciar sesión en este momento

admin-too-many-browser-sessions-are-open-wait-a-few = Hay demasiadas sesiones de navegador abiertas. Espere unos minutos e inténtelo de nuevo, o reinicie Analyte.

admin-analyte-could-not-start-a-browser-session-try-again = Analyte no pudo iniciar una sesión de navegador. Inténtelo de nuevo; si sigue ocurriendo, facilite a soporte los detalles de abajo.

admin-you-cannot-sign-out-right-now = No puede cerrar la sesión en este momento

admin-analyte-cannot-check-browser-sessions-any-more-restart-analyte-2 = Analyte ya no puede comprobar las sesiones del navegador. Reinicie Analyte; eso cierra la sesión de todos.

admin-too-many-live-pages = Demasiadas páginas en vivo

admin-analyte-keeps-a-few-pages-live-at-once-and = Analyte mantiene unas pocas páginas en vivo a la vez, y todas están en uso. Las páginas siguen funcionando; recargue una para ver qué cambió o cierre una pestaña.

admin-no-admin-page-at-this-address = no hay ninguna página de administración en esta dirección

admin-static-asset-not-found = recurso estático no encontrado

admin-admin-form-exceeds-limit = el formulario de administración supera el límite

admin-admin-request-deadline-exceeded = se superó el plazo de la solicitud de administración

admin-admin-session-lookup-failed = falló la búsqueda de la sesión de administración

admin-admin-session-header-invalid = cabecera de sesión de administración no válida

admin-every-admin-live-stream-is-in-use = todos los flujos en vivo de administración están en uso

admin-page-could-not-be-written = no se pudo escribir la página: { $error }

admin-check-the-item-and-try-again-if-this-keeps = Compruebe el elemento e inténtelo de nuevo; si sigue ocurriendo, facilite a soporte los detalles de abajo.

admin-process-again-reads-the-item-s-original-message-so = Procesar de nuevo lee el mensaje original del elemento, así que necesita exactamente uno. Una vez resuelto el elemento, use Marcar como resuelto.

admin-admin-deadline-of-ms-exceeded = se superó el plazo de administración { $label } de { $as-millis } ms

admin-the-page-failed-too = { $alert }; la página también falló: { $render }

admin-open-the-lab-app = Abrir la aplicación del laboratorio

admin-open-its-setup = Abrir su configuración

admin-item-not-found = Elemento no encontrado

admin-there-is-no-item-with-this-number = No hay ningún elemento con este número

admin-go-back-to-needs-review-and-pick-one-from = Vuelva a Requiere revisión y elija uno de la lista.

admin-parked-item-not-found = elemento apartado no encontrado

admin-machine-not-found = Equipo no encontrado

admin-no-machine-is-called-this = Ningún equipo se llama así

admin-go-back-to-machines-and-pick-one-from-the = Vuelva a Equipos y elija uno de la lista.

admin-machine-not-running-and-not-listed = el equipo no está en funcionamiento ni en la lista

admin-this-needs-a-signed-in-browser-session = Esto requiere una sesión de navegador iniciada

admin-removing-a-machine-changes-settings-so-it-needs-a = Eliminar un equipo cambia la configuración, así que requiere una sesión de navegador iniciada

admin-lab-apps-hold-addresses-and-keys-so-their-pages = Las aplicaciones del laboratorio contienen direcciones y claves, así que sus páginas requieren una sesión de navegador iniciada

admin-setup-changes-settings-so-its-pages-need-a-signed = Configuración cambia ajustes, así que sus páginas requieren una sesión de navegador iniciada

admin-analyte-records-who-sends-again-or-changes-a-hold = Analyte registra quién vuelve a enviar o cambia una retención, así que esto requiere una sesión de navegador iniciada

admin-the-overview-could-not-be-shown-just-now = El resumen no se pudo mostrar en este momento

admin-reading-not-found = Lectura no encontrada

admin-readings-are-numbered-from-1 = Las lecturas se numeran desde 1

admin-open-the-message-again-from-its-machine-s-page = Vuelva a abrir el mensaje desde la página de su equipo.

admin-this-message-has-no-reading-with-this-number = Este mensaje no tiene ninguna lectura con este número

admin-its-machine-s-page-lists-its-messages-with-their = La página de su equipo lista sus mensajes con su lectura más reciente.

admin-sign-in-first = Inicie sesión primero

admin-sign-in-with-the-admin-key-then-open-the = Inicie sesión con la clave de administración y vuelva a abrir la página.

admin-this-form-is-from-an-older-or-another-session = Este formulario es de una sesión anterior o de otra sesión

admin-open-the-item-again-and-repeat-the-action-if = Vuelva a abrir el elemento y repita la acción; si la página lo pide, inicie sesión primero.

admin-that-could-not-be-done = No se pudo hacer

admin-already-resolved = Ya resuelto

admin-this-item-is-already-resolved = Este elemento ya está resuelto

admin-its-history-on-the-item-page-says-when-it = Su historial en la página del elemento indica cuándo, cómo y por qué se resolvió.

admin-cannot-process-this-item-again = No se puede procesar de nuevo este elemento

admin-this-item-is-not-linked-to-exactly-one-stored = Este elemento no está vinculado a exactamente un mensaje guardado

admin-the-original-message-is-no-longer-kept = El mensaje original ya no se conserva

admin-data-keeping-removed-the-original-message = La conservación de datos eliminó el mensaje original

admin-it-cannot-be-shown-or-read-again-the-item = No se puede mostrar ni volver a leer. El elemento y su historial se conservan.

admin-nothing-more-to-show = No hay nada más que mostrar

admin-there-are-no-more-original-bytes-for-this-record = No hay más bytes originales para este registro

admin-go-back-to-the-item-to-see-its-other = Vuelva al elemento para ver sus otros registros vinculados.

admin-analyte-could-not-read-its-settings-just-now = Analyte no pudo leer su configuración en este momento

admin-analyte-could-not-read-its-stored-data-just-now = Analyte no pudo leer sus datos guardados en este momento

admin-analyte-took-too-long = Analyte tardó demasiado

admin-positive-interpretation-version-required = se requiere una versión de interpretación positiva

admin-interpretation-not-found = interpretación no encontrada

admin-authenticated-session-required = se requiere una sesión autenticada

admin-authenticated-csrf-session-required = se requiere una sesión CSRF autenticada

admin-parked-item-already-resolved = el elemento apartado ya está resuelto

admin-linked-receipt-purged-by-retention = la recepción vinculada se depuró por la conservación

admin-no-linked-raw-evidence-at-this-cursor = no hay evidencia original vinculada en este cursor

admin-this-page-could-not-be-shown-give-the-details = No se pudo mostrar esta página. Facilite a soporte los detalles de abajo.

admin-item-added = – elemento { $item } añadido: { $title }

admin-item-3 = – elemento { $item } { $action }

admin-order-message-2 = – mensaje de la orden { $order }{ " " }

admin-order-3 = – orden { $order }{ " " }

admin-sample-2 = – muestra { $sample }{ " " }

admin-sample-3 = – muestra { $shown }{ " " }

admin-delivered-to = entregado a { $lab-app }

admin-sending-to-failed-will-retry = el envío a { $lab-app } falló, se reintentará

admin-sending-to-was-cut-off-will-retry = el envío a { $lab-app } se interrumpió, se reintentará

admin-rejected-by = rechazado por { $lab-app }

admin-sending-to-paused-lab-app-settings-need-repair = envío a { $lab-app } en pausa: hay que reparar la configuración de la aplicación del laboratorio

admin-reports-a-conflict = { $lab-app } informa de un conflicto

admin-sending-to-tried-times =
    { $outcome ->
        [cut-off] el envío a { $lab-app } se interrumpió · intentado { $count } veces, { $first } – { $last }
       *[failed] el envío a { $lab-app } falló · intentado { $count } veces, { $first } – { $last }
    }

admin-next-try-after = { " " }· próximo intento después de { $next }

admin-added-machine = añadió el equipo { $named }

admin-saved-the-settings-of = guardó la configuración de { $named }

admin-removed-machine-2 = eliminó el equipo { $named }

admin-confirmed-the-settings-of-for-its-reported-software = confirmó la configuración de { $named } para el software que indica

admin-added-lab-app = añadió la aplicación del laboratorio { $named }

admin-saved-lab-app = guardó la aplicación del laboratorio { $named }

admin-removed-lab-app = eliminó la aplicación del laboratorio { $named }

admin-recorded-3 = registró { $action }

admin-every-try = Cada intento

admin-change = Cambio

admin-stored = Guardado

admin-message-stored = mensaje guardado

admin-message-stored-could-not-be-read = mensaje guardado, no se pudo leer

admin-not-read-yet = Todavía sin leer

admin-message-stored-not-read-yet = mensaje guardado, todavía sin leer

admin-no-results-2 = sin resultados

admin-not-recorded-2 = (no registrado)

admin-asked-analyte-to-restart = pidió reiniciar Analyte

admin-placed-a-hold-under-data-keeping = aplicó una retención en Conservación de datos

admin-released-a-hold-under-data-keeping = liberó una retención en Conservación de datos

admin-removed-data-past-its-keeping-time = eliminó datos que superaron su tiempo de conservación

admin-queued-a-delivery-to-send-again = puso en cola una entrega para volver a enviarla

admin-processed-a-message-again = procesó de nuevo un mensaje

admin-recovered-an-interrupted-delivery = recuperó una entrega interrumpida

admin-restored-the-store-from-a-backup = restauró el almacén desde una copia de seguridad

admin-settled-an-order-s-outcome = resolvió el desenlace de una orden

admin-retried-an-alert = reintentó una alerta

admin-reading-recorded = : lectura { $version } registrada

admin-by-at = { $what } por { $actor } a las{ " " }

admin-from-arrived = De { $machine } · llegada{ " " }

admin-admin-session = sesión de administración

admin-it-still-needs-review = ; todavía requiere revisión

admin-recorded-as-a-resend = Registrado como reenvío

admin-recorded-as-a-resend-in-line = registrado como reenvío

admin-rerun-queued = Repetición en cola

admin-rerun-queued-in-line = repetición en cola

admin-correction-queued = Corrección en cola

admin-correction-queued-in-line = corrección en cola

admin-superseded-by-the-receipt-with-a-tube-id = Sustituido por la recepción con ID del tubo

admin-superseded-by-the-receipt-with-a-tube-id-in-line = sustituido por la recepción con ID del tubo

admin-no-results-in-it = no contiene resultados

admin-oldest = { $items } · el más antiguo{ " " }

admin-oldest-not-recorded = { $items } · el más antiguo no está registrado

admin-key-missing = Falta la clave: { $one }.

admin-keys-missing-and = Faltan las claves: { $join } y { $last }.

admin-set-at = Configurada en { $set-at }

admin-set-in-the-service-environment = Configurada en el entorno del servicio ({ $variable })

admin-last-delivered = { "Última entrega " }

admin-no-delivery-in-the-kept-records = No hay ninguna entrega en los registros conservados

admin-nothing-delivered-yet = Todavía no se ha entregado nada

admin-last-try = { "Último intento " }

admin-next-try = { "próximo intento " }

admin-next-try-due = próximo intento pendiente

admin-a-try-is-under-way = hay un intento en curso

admin-no-set-up-machine-sends-here = Ningún equipo configurado envía aquí

admin-its-keys-are-set-now-analyte-uses-them-after = Sus claves ya están configuradas; Analyte las usa después de reiniciarse.

admin-set-on-date = Configurada el { $day } de { $month }

admin-set-on-date-year = Configurada el { $day } de { $month } de { $year }

admin-scheduled-on-the-machine = Programada en el equipo

admin-in-progress-on-the-machine = En curso en el equipo

admin-cancelled-by-the-machine = Cancelada por el equipo

admin-not-sent-yet = Todavía sin enviar

admin-not-sent-yet-in-line = todavía sin enviar

admin-sent-not-yet-accepted = Enviada, todavía sin aceptar

admin-sent-not-yet-accepted-in-line = enviada, todavía sin aceptar

admin-accepted-by-the-machine = Aceptada por el equipo

admin-accepted-by-the-machine-in-line = aceptada por el equipo

admin-rejected-by-the-machine = Rechazada por el equipo

admin-rejected-by-the-machine-in-line = rechazada por el equipo

admin-cancel-requested = Cancelación solicitada

admin-cancel-requested-in-line = cancelación solicitada

admin-outcome-unknown-check-the-machine = Desenlace desconocido: compruebe el equipo

admin-outcome-unknown-check-the-machine-in-line = desenlace desconocido: compruebe el equipo

admin-delivered = Entregada

admin-rejected-by-the-lab-app = Rechazada por la aplicación del laboratorio

admin-paused-lab-app-settings-need-repair = En pausa: hay que reparar la configuración de la aplicación del laboratorio

admin-lab-app-reports-a-conflict = La aplicación del laboratorio informa de un conflicto

admin-not-sent-the-lab-app-takes-no-notices = No enviado: la aplicación del laboratorio no acepta avisos

admin-will-retry = Se reintentará

admin-serial = serie { $serial }

admin-port = puerto { $port }

admin-recording-counts = { $messages } conservados, { $exchanges } intercambios desde el inicio
admin-recordings = Grabaciones
admin-recording-copy-review = La copia sustituye los nombres, identificadores y fechas de nacimiento de los pacientes. Los comentarios dentro de los resultados se conservan tal como se escribieron. Revise la copia antes de compartirla.
admin-recording-original-cli = Las grabaciones originales contienen datos de pacientes. Exporte un original solo desde la línea de comandos.
admin-recording-none = No hay grabaciones guardadas para este equipo.
admin-recording-reason-hint = Indique un motivo para el registro de auditoría. Evite incluir datos de pacientes en el motivo.
admin-recording-file = Archivo
admin-recording-size = Tamaño en bytes
admin-recording-last-change = Última modificación
admin-recording-action = Acción
admin-recording-download = Descargar una copia desidentificada
admin-recording-copy-preparing = Preparando la copia…
admin-recording-copy-ready = La copia está lista para guardarse.
admin-recording-download-failed = No se pudo descargar la copia.
admin-recording-reason-required = Indique un motivo para descargar la copia.
admin-recording-download-busy = Se está preparando otra copia. Vuelva a intentarlo cuando termine.

admin-refused-connections-from-the-last-at = Se rechazaron { $count } conexiones de { $peer }, la última a las { $at }

admin-refused-a-connection-from-at = Se rechazó una conexión de { $peer } a las { $at }

admin-leaves-a-report-s-status-empty-when-the-report = Deja vacío el estado de un informe cuando el informe es final; Analyte solo interpreta como final un estado de informe vacío.

admin-leaves-a-result-s-status-empty-when-the-result = Deja vacío el estado de un resultado cuando el resultado es final; Analyte solo interpreta como final un estado de resultado vacío.

admin-puts-several-records-in-one-frame-analyte-reads-each = Pone varios registros en una trama; Analyte lee cada registro después de que la trama supere su comprobación.

admin-marks-its-text-as-utf-8-a-name-its = Marca su texto como UTF-8, un nombre que su versión de HL7 todavía no tenía; Analyte lee el texto como UTF-8.

admin-uses-escape-codes-analyte-does-not-translate-analyte-keeps = Usa códigos de escape que Analyte no traduce; Analyte los conserva tal como están escritos y nunca los usa para identificar una muestra o un resultado.

admin-sends-frames-of-a-size-other-than-the-standard = Envía tramas de un tamaño distinto al del estándar; Analyte acepta tramas hasta el límite de la configuración de este equipo.

admin-while-the-machine-sends-analyte-waits-for-each-part = Mientras el equipo envía, Analyte espera cada parte el tiempo que indica la configuración de este equipo, no el predeterminado del estándar.

admin-while-analyte-sends-it-waits-for-the-machine-s = Mientras Analyte envía, espera las respuestas del equipo el tiempo que indica la configuración de este equipo, no el predeterminado del estándar.

admin-writes-check-digits-in-lowercase-analyte-accepts-them-only = Escribe los dígitos de control en minúsculas; Analyte solo los acepta cuando la comprobación es correcta.

admin-of-open = { $open } de { $links } abiertos

admin-of-delivered = { " " }· { $done } de { $total } entregados

admin-delivered-2 = { $total } entregados

admin-port-open-since = Puerto { $port } abierto desde { $since }

admin-port-not-open-since = Puerto { $port } sin abrir desde { $since }

admin-port-of-usb-adapter-open-since = Puerto del adaptador USB { $serial } abierto desde { $since }

admin-port-of-usb-adapter-not-open-since = Puerto del adaptador USB { $serial } sin abrir desde { $since }

admin-machine-connected-since = Equipo conectado{ $port } desde { $since }

admin-listening-nothing-connected-since = Escuchando{ $port }, nada conectado desde { $since }

admin-not-listening-since = Sin escuchar{ $port } desde { $since }

admin-connected-to-since = Conectado a { $machine } desde { $since }

admin-no-connection-to-since = Sin conexión con { $machine } desde { $since }

admin-watching = Vigilando { $folder }

admin-not-watching-since = Sin vigilar { $folder } desde { $since }

admin-on-port = { " " }en el puerto { $port }

admin-check-that-the-usb-adapter-or-cable-is-plugged = Compruebe que el adaptador USB o el cable está conectado a este ordenador, que { $port } es el puerto correcto y que ningún otro programa lo está usando.

admin-check-that-the-usb-adapter-with-serial-is-plugged = Compruebe que el adaptador USB con número de serie { $serial } está conectado a este ordenador y que ningún otro programa está usando su puerto.

admin-only = Solo { $addresses }

admin-serial-2 = Serie

admin-usb-adapter = Adaptador USB

admin-network = Red

admin-watched-folder = Carpeta vigilada

admin-empty-h-12-in-a-documented-upload-is-treated = Un H.12 vacío en un envío documentado se trata como producción.

admin-one-repeated-enq-before-any-frame-can-recover-a = Un ENQ repetido antes de cualquier trama puede recuperar un ACK de establecimiento perdido.

admin-answer-record-format-hl7-barcode-queries = Responder a las consultas HL7 de código de barras en formato de registro
admin-echoes-result-category-and-control-id-in-ack = Repetir la categoría y el identificador de control en el acuse de resultado

admin-reads-combined-patient-values-and-divides-control-uploads-into = Lee los valores combinados de pacientes y divide los envíos de controles en sus filas originales.

admin-puts-the-upload-category-in-msh-16-analyte-reads = Pone la categoría del envío en MSH-16. Analyte lee esa categoría en los envíos de resultados.

admin-ends-each-message-line-with-cr-lf-instead-of = Termina cada línea del mensaje con CR LF en lugar de CR; Analyte lee las líneas de esa forma.

admin-ends-each-message-line-with-lf-instead-of-cr = Termina cada línea del mensaje con LF en lugar de CR; Analyte lee las líneas de esa forma.

admin-when-both-sides-start-at-the-same-moment-analyte = Cuando ambos lados empiezan en el mismo momento, Analyte va primero en lugar del equipo.

admin-found-by-its-usb-serial-number-so-it-keeps = Se encuentra por su número de serie USB, así que sigue funcionando si Windows asigna otro nombre de puerto al adaptador.

admin-last-data-2 = { "últimos datos " }

admin-last-data-3 = { "Últimos datos " }

admin-nothing-received-yet-2 = todavía no se ha recibido nada

admin-could-not-be-read = No se pudo leer

admin-read-no-results = Leído · sin resultados

admin-check-the-network-cable-and-the-machine-s-host = Compruebe el cable de red y los ajustes del host del equipo.

admin-check-that-the-folder-exists-and-that-analyte-s = Compruebe que la carpeta existe y que la cuenta del servicio de Analyte puede leerla.

admin-lab-app-answer-http = Respuesta de la aplicación del laboratorio: HTTP { $status }

admin-record = registro { $record }

admin-record-field-2 = registro { $record }, campo { $field }

admin-the-machine-sent-no-test-code-in = El equipo no envió ningún código de prueba en { $at }.

admin-the-message-has-no-sample-id-in = El mensaje no tiene ID de muestra en { $at }.

admin-the-value-this-machine-s-settings-use-to-tell = Falta en { $at } el valor que la configuración de este equipo usa para distinguir los resultados.

admin-the-value-in-is-of-a-kind-analyte-cannot = El valor de { $at } es de un tipo que Analyte no puede leer con seguridad.

admin-the-processing-mode-in-is-missing-or-not-one = El modo de procesamiento de { $at } falta o no es uno que Analyte conozca.

admin-the-time-in-could-not-be-read-the-text = No se pudo leer la hora de { $at }; se conserva el texto tal como se envió.

admin-the-result-s-final-status-comes-from-what-this = El estado final del resultado procede de lo que está documentado que envía este equipo, no del mensaje, y el contrato de la aplicación del laboratorio en uso no puede indicarlo.

admin-part-of-this-message-needs-review-and-this-machine = Parte de este mensaje requiere revisión, y los resultados de este equipo se registran todos juntos o ninguno, así que no se registró ninguno.

admin-results-in-this-message-conflict-with-results-this-machine = Los resultados de este mensaje entran en conflicto con resultados que este equipo envió antes, así que no se registró ninguno.

admin-the-connection-timed-out-or-closed-before-the-message = La conexión caducó o se cerró antes de que el mensaje estuviera completo; la parte que llegó se conserva.

admin-the-message-arrived-while-too-many-messages-were-waiting = El mensaje llegó mientras demasiados mensajes esperaban para guardarse, así que Analyte lo conservó aquí sin leerlo.

admin-the-machine-sent-an-edited-result-whose-content-looks = El equipo envió un resultado editado cuyo contenido parece no haber cambiado, así que Analyte no puede saber qué se editó.

admin-the-machine-answered-that-it-could-not-cancel-a = El equipo respondió que no podía cancelar una prueba que antes había indicado como cancelada por sí mismo.

admin-this-order-was-stored-before-analyte-kept-each-order = Esta orden se guardó antes de que Analyte conservara el modelo de equipo de cada orden, así que su evento para la aplicación del laboratorio no puede indicar el modelo. El estado de la orden en esta página se conserva; comunique ese estado a la aplicación del laboratorio.

admin-analyte-asked-this-machine-for-its-next-results-and = Analyte pidió a este equipo sus siguientes resultados, y es posible que el equipo los considere enviados antes de que su respuesta quedara guardada de forma segura.

admin-test-code-missing = Falta el código de prueba

admin-test-code-missing-in-line = falta el código de prueba

admin-sample-id-missing = Falta el ID de muestra

admin-sample-id-missing-in-line = falta el ID de muestra

admin-value-is-not-the-expected-kind = El valor no es del tipo esperado

admin-value-is-not-the-expected-kind-in-line = el valor no es del tipo esperado

admin-text-with-formatting-codes = Texto con códigos de formato

admin-text-with-formatting-codes-in-line = texto con códigos de formato

admin-result-classified-more-than-one-way = Resultado clasificado de más de una forma

admin-result-classified-more-than-one-way-in-line = resultado clasificado de más de una forma

admin-status-only-update = Actualización solo de estado

admin-status-only-update-in-line = actualización solo de estado

admin-result-report-incomplete = Informe de resultados incompleto

admin-result-report-incomplete-in-line = informe de resultados incompleto

admin-result-status-not-final = Estado del resultado no final

admin-result-status-not-final-in-line = estado del resultado no final

admin-processing-the-message-again-with-the-current-settings-produced = Procesar de nuevo el mensaje con la configuración actual no produjo resultados.

admin-piece-resent-with-other-content = Parte reenviada con otro contenido

admin-piece-resent-with-other-content-in-line = parte reenviada con otro contenido

admin-the-machine-sent-the-same-numbered-piece-of-a = El equipo envió dos veces la misma parte numerada de un mensaje, con contenido distinto.

admin-piece-arrived-out-of-turn = Parte recibida fuera de turno

admin-piece-arrived-out-of-turn-in-line = parte recibida fuera de turno

admin-a-piece-of-a-message-arrived-when-no-transfer = Llegó una parte de un mensaje cuando no había ninguna transferencia abierta desde el equipo.

admin-message-not-expected = Mensaje no esperado

admin-message-not-expected-in-line = mensaje no esperado

admin-a-message-arrived-that-analyte-did-not-expect-or = Llegó un mensaje que Analyte no esperaba, o mientras demasiados mensajes estaban en espera.

admin-processing-interrupted = Procesamiento interrumpido

admin-processing-interrupted-in-line = procesamiento interrumpido

admin-processing-of-this-message-stopped-before-it-was-confirmed = El procesamiento de este mensaje se detuvo antes de confirmarse como completo.

admin-returned-work-differs-from-the-order-sent = El trabajo devuelto difiere de la orden enviada

admin-returned-work-differs-from-the-order-sent-in-line = el trabajo devuelto difiere de la orden enviada

admin-the-work-the-machine-returned-differs-from-the-order = El trabajo que devolvió el equipo difiere de la orden que Analyte le envió.

admin-results-held-back-for-review = Resultados retenidos para revisión

admin-results-held-back-for-review-in-line = resultados retenidos para revisión

admin-results-conflict-with-earlier-ones = Los resultados entran en conflicto con otros anteriores

admin-results-conflict-with-earlier-ones-in-line = los resultados entran en conflicto con otros anteriores

admin-message-too-large = Mensaje demasiado grande

admin-message-too-large-in-line = mensaje demasiado grande

admin-the-message-was-larger-than-the-size-limit-for = El mensaje superaba el límite de tamaño de este equipo.

admin-the-connection-was-stopped-while-the-message-was-arriving = La conexión se detuvo mientras llegaba el mensaje; la parte que llegó se conserva.

admin-message-not-finished-in-time = Mensaje no terminado a tiempo

admin-message-not-finished-in-time-in-line = mensaje no terminado a tiempo

admin-the-machine-did-not-finish-sending-the-message-in = El equipo no terminó de enviar el mensaje a tiempo; la parte que llegó se conserva.

admin-message-arrived-while-busy = Mensaje recibido con el sistema ocupado

admin-message-arrived-while-busy-in-line = mensaje recibido con el sistema ocupado

admin-check-characters-do-not-match = Los caracteres de control no coinciden

admin-check-characters-do-not-match-in-line = los caracteres de control no coinciden

admin-the-check-characters-at-the-end-of-the-message = Los caracteres de control del final del mensaje no coinciden con su contenido.

admin-transfer-cut-off-or-refused = Transferencia interrumpida o rechazada

admin-transfer-cut-off-or-refused-in-line = transferencia interrumpida o rechazada

admin-the-transfer-from-the-machine-did-not-finish-or = La transferencia desde el equipo no terminó o se rechazó; lo que llegó se conserva.

admin-edited-result-kept-for-review = Resultado editado retenido para revisión

admin-edited-result-kept-for-review-in-line = resultado editado retenido para revisión

admin-transfer-cut-off = Transferencia interrumpida

admin-transfer-cut-off-in-line = transferencia interrumpida

admin-the-machine-stopped-sending-before-the-message-was-complete = El equipo dejó de enviar antes de que el mensaje estuviera completo; las partes que llegaron se conservan.

admin-transfer-cut-off-by-a-stop = Transferencia interrumpida por una detención

admin-transfer-cut-off-by-a-stop-in-line = transferencia interrumpida por una detención

admin-analyte-stopped-while-the-machine-was-sending-the-pieces = Analyte se detuvo mientras el equipo enviaba; las partes que había confirmado se conservan.

admin-lab-app-already-has-different-content = La aplicación del laboratorio ya tiene un contenido distinto

admin-lab-app-already-has-different-content-in-line = la aplicación del laboratorio ya tiene un contenido distinto

admin-the-lab-app-already-holds-different-content-under-this = La aplicación del laboratorio ya tiene un contenido distinto con el ID de esta entrega.

admin-machine-s-cancel-answers-disagree = Las respuestas de cancelación del equipo no coinciden

admin-machine-s-cancel-answers-disagree-in-line = las respuestas de cancelación del equipo no coinciden

admin-order-event-not-sent = Evento de la orden no enviado

admin-order-event-not-sent-in-line = evento de la orden no enviado

admin-result-kept-for-review = Resultado retenido para revisión

admin-result-kept-for-review-in-line = resultado retenido para revisión

admin-already-received = ya recibido

admin-delivery-stored-for-another-contract = Entrega guardada para otro contrato

admin-delivery-stored-for-another-contract-in-line = entrega guardada para otro contrato

admin-unexpected-answer-from-the-lab-app = Respuesta inesperada de la aplicación del laboratorio

admin-unexpected-answer-from-the-lab-app-in-line = respuesta inesperada de la aplicación del laboratorio

admin-this-pc-s-time-zone = Zona horaria de este ordenador ({ $name })

admin-page-loaded = Página cargada { $zone }

admin-unix-time-not-a-valid-date = Hora Unix { $seconds } (no es una fecha válida)

admin-this-pc-s-time-zone-2 = Zona horaria de este ordenador

admin-less-than-a-minute-ago = hace menos de un minuto

admin-unknown-clock-moved-back = desconocido (el reloj retrocedió)

admin-off-for-other-users-because-the-analyte-users-group = Desactivado para otros usuarios porque falta el grupo de usuarios de Analyte, así que solo los administradores pueden iniciar sesión con Windows

admin-off-because = Desactivado porque { $why }

admin-on = Activado

admin-cannot-send-to-lab-app-its-api-key-or = No se puede enviar a la aplicación del laboratorio { $destination }: falta su clave de API o su clave de firma. Introdúzcalas en la página Aplicaciones del laboratorio (o en el entorno del servicio) y luego reinicie. { admin-kept-and-never-deleted }

admin-cannot-send-to-lab-app-it-is-not-set = No se puede enviar a la aplicación del laboratorio { $destination }: ya no está configurada. { $from }: { $items } { admin-kept-item-agreement }. Añada la aplicación del laboratorio { $destination } en la página Aplicaciones del laboratorio y luego reinicie para enviarlos.

admin-wait-for-lab-app-they-are-sent-after-the = { $from }: { $items } esperan a la aplicación del laboratorio { $destination }; se envían después del próximo reinicio.{ $held }

admin-count-failures =
    { $count ->
        [one] { $number } fallo
        [many] { $number } fallos
       *[other] { $number } fallos
    }

admin-count-warnings =
    { $count ->
        [one] { $number } aviso
        [many] { $number } avisos
       *[other] { $number } avisos
    }

admin-count-tests =
    { $count ->
        [one] { $number } prueba
        [many] { $number } pruebas
       *[other] { $number } pruebas
    }

admin-count-notes =
    { $count ->
        [one] { $number } nota
        [many] { $number } notas
       *[other] { $number } notas
    }

admin-count-days =
    { $count ->
        [one] { $number } día
        [many] { $number } días
       *[other] { $number } días
    }

admin-count-bytes =
    { $count ->
        [one] { $number } byte
        [many] { $number } bytes
       *[other] { $number } bytes
    }

admin-count-items-need =
    { $count ->
        [one] { $number } elemento requiere revisión
        [many] { $number } elementos requieren revisión
       *[other] { $number } elementos requieren revisión
    }

admin-count-orders =
    { $count ->
        [one] { $number } orden
        [many] { $number } órdenes
       *[other] { $number } órdenes
    }

admin-count-things-need =
    { $count ->
        [one] { $number } asunto requiere su atención
        [many] { $number } asuntos requieren su atención
       *[other] { $number } asuntos requieren su atención
    }

admin-count-waiting-results =
    { $count ->
        [one] { $number } resultado en espera
        [many] { $number } resultados en espera
       *[other] { $number } resultados en espera
    }

admin-count-results =
    { $count ->
        [one] { $number } resultado
        [many] { $number } resultados
       *[other] { $number } resultados
    }

admin-count-failed-tries =
    { $count ->
        [one] { $number } intento fallido
        [many] { $number } intentos fallidos
       *[other] { $number } intentos fallidos
    }

admin-count-links =
    { $count ->
        [one] { $number } enlace
        [many] { $number } enlaces
       *[other] { $number } enlaces
    }

admin-count-machines =
    { $count ->
        [one] { $number } equipo
        [many] { $number } equipos
       *[other] { $number } equipos
    }

admin-count-lab-apps =
    { $count ->
        [one] { $number } aplicación del laboratorio
        [many] { $number } aplicaciones del laboratorio
       *[other] { $number } aplicaciones del laboratorio
    }

admin-count-results-or-order-messages =
    { $count ->
        [one] { $number } resultado o mensaje de orden
        [many] { $number } resultados o mensajes de orden
       *[other] { $number } resultados o mensajes de orden
    }

admin-the-test-code-in-does-not-split-into-the = El código de prueba de { $at } no se divide en las partes que indica la definición de este equipo.

admin-the-text-in-carries-formatting-codes-analyte-keeps-them = El texto de { $at } contiene códigos de formato; Analyte los conserva tal como se enviaron y no los convierte en texto simple.

admin-the-text-in-uses-an-escape-code-that-this = El texto de { $at } usa un código de escape que la configuración de este equipo no indica cómo leer.

admin-this-machine-s-quality-control-rules-give-the-result = Las reglas de control de calidad de este equipo dan al resultado de { $at } más de una clasificación.

admin-the-message-in-only-changes-a-result-s-status = El mensaje de { $at } solo cambia el estado de un resultado, y Analyte todavía no puede registrar ese tipo de actualizaciones.

admin-the-result-report-in-lacks-a-field-or-a = Al informe de resultados de { $at } le falta un campo, o un estado de resultado, que todo informe debe tener.

admin-the-value-in-is-not-a-number-but-this = El valor de { $at } no es un número, pero la definición de este equipo espera un número para este código de prueba.

admin-the-value-in-is-not-a-code-but-this = El valor de { $at } no es un código, pero la definición de este equipo espera un código para este código de prueba.

admin-the-value-in-is-neither-a-number-nor-a = El valor de { $at } no es ni un número ni un código, pero la definición de este equipo espera uno de los dos para este código de prueba.

admin-the-result-status-in-is-not-final-but-this = El estado del resultado de { $at } no es final, pero este equipo está configurado para enviar solo resultados finales.

admin-the-result-was-recorded-as-but-kept-for-review = El resultado se registró como { $what }, pero se retuvo para revisión: no tiene ID de muestra o contiene un valor que Analyte no puede leer con seguridad.

admin-the-lab-app-sent-version-of-an-order-after = La aplicación del laboratorio envió la versión { $offered } de una orden cuando Analyte ya tenía la versión { $kept }; Analyte conservó la versión { $kept }.

admin-the-lab-app-sent-other-content-under-version-of = La aplicación del laboratorio envió otro contenido con la versión { $kept } de una orden que Analyte ya tenía; Analyte conservó su copia.

admin-not-named-in-its-definition = No se indica en su definición

admin-only-when-its-program-entry-has-capture-true = Solo cuando su entrada en el programa tiene capture = true

admin-not-recorded-older-data-analyte-does-not-guess-them = No registrado (datos anteriores); Analyte no los adivina

admin-namespace-not-recorded = Espacio de nombres no registrado

admin-a-cancel-request-was-pending-then = ; entonces había una solicitud de cancelación pendiente

admin-kept-never-deleted = Conservado, nunca eliminado

admin-test-code-parts-do-not-match = Las partes del código de prueba no coinciden

admin-test-code-parts-do-not-match-in-line = las partes del código de prueba no coinciden

admin-value-cannot-be-read = No se puede leer el valor

admin-value-cannot-be-read-in-line = no se puede leer el valor

admin-escape-code-not-agreed = Código de escape no acordado

admin-escape-code-not-agreed-in-line = código de escape no acordado

admin-processing-mode-unknown = Modo de procesamiento desconocido

admin-processing-mode-unknown-in-line = modo de procesamiento desconocido

admin-no-results-in-the-message = No hay resultados en el mensaje

admin-no-results-in-the-message-in-line = no hay resultados en el mensaje

admin-time-cannot-be-read = No se puede leer la hora

admin-time-cannot-be-read-in-line = no se puede leer la hora

admin-incomplete-astm-report = Informe ASTM incompleto

admin-incomplete-astm-report-in-line = informe ASTM incompleto

admin-the-analyzer-did-not-report-normal-completion = El analizador no informó de una finalización normal.

admin-preliminary-report = Informe preliminar

admin-preliminary-report-in-line = informe preliminar

admin-the-analyzer-marked-the-report-preliminary = El equipo marcó el informe como preliminar.

admin-final-status-cannot-be-sent = No se puede enviar el estado final

admin-final-status-cannot-be-sent-in-line = no se puede enviar el estado final

admin-this-machine-sends-no-run-number-that-stays-the = Este equipo no envía ningún número de ejecución que se mantenga, y su código de paciente no es un ID de muestra fiable, así que Analyte no puede distinguir este resultado de otros.

admin-result-identity-repeated = Identidad del resultado repetida

admin-result-identity-repeated-in-line = identidad del resultado repetida

admin-two-results-in-this-message-would-have-the-same = Dos resultados de este mensaje tendrían la misma identidad, y ningún subidentificador los distingue.

admin-the-device-time-or-sequence-number-that-this-machine = Falta el dispositivo, la hora o el número de secuencia que la configuración de este equipo usa para distinguir los resultados.

admin-result-identity-not-trusted = Identidad del resultado no fiable

admin-result-identity-not-trusted-in-line = identidad del resultado no fiable

admin-this-machine-s-sequence-numbers-can-start-over-so = Los números de secuencia de este equipo pueden volver a empezar, así que no permiten distinguir los resultados sin una ejecución y una revisión fiables.

admin-this-machine-s-messages-carry-no-trusted-result-or = Los mensajes de este equipo no contienen ninguna identidad fiable de resultado o de ejecución, y no indican si un resultado es de paciente o de control de calidad.

admin-processing-again-produced-no-results = Procesar de nuevo no produjo resultados

admin-processing-again-produced-no-results-in-line = procesar de nuevo no produjo resultados

admin-result-differs-from-an-earlier-one = El resultado difiere de uno anterior

admin-result-differs-from-an-earlier-one-in-line = el resultado difiere de uno anterior

admin-a-result-came-with-other-content-under-the-same = Llegó un resultado con otro contenido bajo la misma identidad que un resultado anterior, y nada lo marca como corrección.

admin-the-message-does-not-give-this-result-an-identity = El mensaje no da a este resultado ninguna identidad, así que Analyte no puede saber si es nuevo, repetido o una corrección.

admin-the-delivery-was-stored-for-a-lab-app-contract = La entrega se guardó para una versión del contrato de la aplicación del laboratorio que esta versión de Analyte no puede enviar.

admin-the-lab-app-answered-that-it-took-the-delivery = La aplicación del laboratorio respondió que aceptó la entrega, pero su respuesta no sigue el contrato de la aplicación del laboratorio, así que Analyte no la cuenta como entregada.

admin-the-lab-app-refused-the-delivery-but-its-answer = La aplicación del laboratorio rechazó la entrega, pero su respuesta no sigue el contrato de la aplicación del laboratorio, así que no se conoce el motivo.

admin-the-lab-app-gave-an-answer-that-the-lab = La aplicación del laboratorio dio una respuesta que el contrato de la aplicación del laboratorio no define para una entrega.

admin-older-order-version-refused = Versión anterior de la orden rechazada

admin-older-order-version-refused-in-line = versión anterior de la orden rechazada

admin-changed-order-refused = Orden modificada rechazada

admin-changed-order-refused-in-line = orden modificada rechazada

admin-error-awos-item-not-retained = elemento AWOS no conservado

admin-error-session-capacity = se alcanzó la capacidad de sesiones de administración; reinicie o espere a que caduquen

admin-error-admin-session-lock-poisoned = bloqueo de sesión de administración envenenado

admin-error-choose-place-or-release = elija aplicar o liberar

admin-error-choose-receipt-or-order = elija recepción u orden

admin-error-store-mismatch = la configuración actual apunta a otro almacén

admin-error-machine-cursor-overflow = desbordamiento del cursor del equipo

admin-error-no-software-check = este equipo no tiene comprobación de versión de software

admin-error-no-software-warning = este equipo no tiene ningún aviso de software activo

admin-error-parked-target-cursor-overflow = desbordamiento del cursor del elemento apartado

admin-waiting-after-restart = «En espera» es normal después de un reinicio

admin-count-recorded-messages =
    { $count ->
        [one] { $number } mensaje
        [many] { $number } mensajes
       *[other] { $number } mensajes
    }

admin-count-failed-exchanges =
    { $count ->
        [one] { $number } intercambio fallido
        [many] { $number } intercambios fallidos
       *[other] { $number } intercambios fallidos
    }

admin-count-machine-problems =
    { $count ->
        [one] { $number } problema
        [many] { $number } problemas
       *[other] { $number } problemas
    }

admin-count-machines-waiting =
    { $count ->
        [one] { $number } en espera del equipo
        [many] { $number } en espera del equipo
       *[other] { $number } en espera del equipo
    }

admin-count-machines-awaiting-setup =
    { $count ->
        [one] { $number } todavía sin configurar
        [many] { $number } todavía sin configurar
       *[other] { $number } todavía sin configurar
    }

admin-count-machines-start-on-restart =
    { $count ->
        [one] { $number } empieza después de un reinicio
        [many] { $number } empiezan después de un reinicio
       *[other] { $number } empiezan después de un reinicio
    }

admin-count-machines-stop-on-restart =
    { $count ->
        [one] { $number } eliminado, se detiene en el reinicio
        [many] { $number } eliminados, se detienen en el reinicio
       *[other] { $number } eliminados, se detienen en el reinicio
    }

admin-count-new-results =
    { $count ->
        [one] { $number } resultado nuevo
        [many] { $number } resultados nuevos
       *[other] { $number } resultados nuevos
    }

admin-count-corrections =
    { $count ->
        [one] { $number } corrección
        [many] { $number } correcciones
       *[other] { $number } correcciones
    }

admin-count-already-received =
    { $count ->
        [one] { $number } resultado ya recibido
        [many] { $number } resultados ya recibidos
       *[other] { $number } resultados ya recibidos
    }

admin-count-conflicts =
    { $count ->
        [one] { $number } resultado en conflicto retenido para revisión
        [many] { $number } resultados en conflicto retenidos para revisión
       *[other] { $number } resultados en conflicto retenidos para revisión
    }

admin-count-unresolved =
    { $count ->
        [one] { $number } resultado sin identidad retenido para revisión
        [many] { $number } resultados sin identidad retenidos para revisión
       *[other] { $number } resultados sin identidad retenidos para revisión
    }

admin-count-waiting-items =
    { $count ->
        [one] { $number } elemento en espera
        [many] { $number } elementos en espera
       *[other] { $number } elementos en espera
    }

admin-kept-item-agreement =
    { $count ->
        [one] se conserva y nunca se elimina
        [many] se conservan y nunca se eliminan
       *[other] se conservan y nunca se eliminan
    }

admin-retained-deliveries =
    { $status ->
        [missing-keys] { admin-cannot-send-to-lab-app-its-api-key-or }
        [not-configured] { admin-cannot-send-to-lab-app-it-is-not-set }
        [delivering] { admin-still-being-delivered-to-lab-app }
       *[waiting] { admin-wait-for-lab-app-they-are-sent-after-the }
    }

admin-message-holds-no-results = El mensaje no contiene resultados.

admin-identity-missing = Falta la identidad del resultado

admin-identity-missing-in-line = falta la identidad del resultado

admin-message-cut-off = Mensaje interrumpido

admin-message-cut-off-in-line = mensaje interrumpido

admin-report-reload = Recargue la página; si sigue ocurriendo, facilite a soporte los detalles de abajo.

admin-report-reload-after = { $reason } { admin-report-reload }

admin-duration-seconds = { $number } s

admin-duration-minutes = { $number } min

admin-duration-hours = { $number } h

admin-ago = hace { $duration }

admin-clock-this-year = { $day } { $month } { $time }

admin-date-line = { $weekday } { $day } { $month } · { $time }

admin-feed-day-today = Hoy · { $weekday } { $day } { $month }

admin-feed-day = { $weekday } { $day } { $month }

admin-feed-day-year = { $weekday } { $day } { $month } { $year }

admin-support-link = Enlace: { $link }

admin-item-number = Elemento { $index }

admin-namespace = Espacio de nombres { $namespace }

admin-execution-nothing = Nada

admin-support-delivery = Entrega { $id }

admin-order-recorded = Registrado: { $recorded }

admin-hold-reason = Motivo: { $reason }

admin-hold-message = Mensaje { $id }

admin-reason-lead = Motivo:{ " " }

admin-raw-receipt-offset = la vista original de la recepción no acepta un desplazamiento de trama

admin-raw-cursor-outside = el cursor de la vista original está fuera de la evidencia conservada

admin-raw-cursor-overflow = desbordamiento del cursor de la vista original

admin-raw-corrupt = la evidencia guardada está dañada

admin-raw-continued = { $what }, continuación

admin-removed-machine-name = Equipo { $machines }

admin-removed-machine-names = Equipos { $machines }

admin-recorded-as-new = nuevo

admin-recorded-as-correction = una corrección

admin-lab-app-answer-unreadable = No se pudo leer la respuesta de la aplicación del laboratorio

admin-lab-app-answer-unreadable-in-line = no se pudo leer la respuesta de la aplicación del laboratorio

admin-page-could-not-be-shown = No se pudo mostrar esta página

admin-activity-from = { $rest } – de { $machine }

admin-activity-a-machine = Un equipo

admin-warning = Aviso

admin-read-results = Leído · { $results }

admin-senders-from = De { $machines }

admin-software-version-not-checked = Versión de software no comprobada con un manual

admin-error-alert-snapshot-too-large = la instantánea de alertas activas supera las 4096 filas

admin-error-alert-retry-endpoint-missing = el destino de reintento de alertas no está configurado

admin-error-receipt-machine-missing = el equipo de la recepción no figura en la configuración actual

admin-error-receipt-page-lost-cursor = la página de recepciones perdió el cursor

admin-error-unknown-receipt = la recepción no existe

admin-alert-unknown-number-waits = esperan un número desconocido de resultados o mensajes de orden

admin-alert-count-waits =
    { $count ->
        [one] { $number } resultado o mensaje de orden en espera
        [many] { $number } resultados o mensajes de orden en espera
       *[other] { $number } resultados o mensajes de orden en espera
    }

admin-alert-cannot-deliver-not-configured = No se puede entregar: ningún equipo ni ninguna aplicación del laboratorio usa el destino { $destination }; { $waiting }. Añada la aplicación del laboratorio { $destination } en la página Aplicaciones del laboratorio y reinicie, o restaure su configuración; los resultados se conservan y se enviarán cuando esté configurada.

admin-alert-cannot-deliver-keys-missing = No se puede entregar: falta la clave de API o la clave de firma del destino de la aplicación del laboratorio { $destination }; { $waiting }, en pausa. Introduzca la clave de API y la clave de firma de la aplicación del laboratorio { $destination } en la página Aplicaciones del laboratorio o en el entorno del servicio y luego reinicie; los resultados se conservan y se enviarán cuando las claves estén configuradas.

admin-definition-evidence = Evidencia de la definición

admin-reading-version = lectura { $version }

admin-software-versions-checked = Versiones de software comprobadas

admin-software-version = Versión del software

admin-last-unexpected-software-version = Última versión inesperada del software

admin-last-seen = Última vez que se vio

admin-software-confirmation = { $actor } comprobó la configuración para el software { $version } el { $time }

admin-software-confirmation-history = Historial de confirmaciones de la versión del software

admin-older-software-confirmations-kept = Las confirmaciones anteriores se conservan en el registro de auditoría.

admin-reported-software-warning = El equipo { $machine } informa que usa el software { $version }. Su configuración se comprobó con { $checked }. Revise la configuración antes de confiar en ella.

admin-unknown-software-warning = Se desconoce la versión del software que informa el equipo { $machine }. Su configuración se comprobó con { $checked }. Revise la configuración antes de confiar en ella.

admin-delivery-position = Número en la cola { $sequence } · Intentos registrados { $tries }
admin-recording-checklist-title = Qué hacer durante la grabación

admin-recording-checklist-patient-samples = Analice algunas muestras habituales de pacientes.

admin-recording-checklist-control = Analice una muestra de control de calidad.

admin-recording-checklist-resend = Reenvíe un resultado finalizado desde el menú del analizador, si esa opción está disponible. Anote la hora y el número de muestra.

admin-recording-checklist-rerun = Vuelva a medir el mismo tubo. Anote la hora y el número de muestra.

admin-recording-checklist-software-version = Anote la versión del software que aparece en el analizador o en su equipo.

admin-recording-checklist-dilution = Analice una muestra diluida si el laboratorio utiliza diluciones.

admin-recording-checklist-barcode-order-request = Si el laboratorio consulta solicitudes por código de barras, organice una prueba supervisada con la consulta de solicitudes activada y un código de prueba. El modo Solo grabar no devuelve solicitudes. Después, restablezca los ajustes de grabación habitual.

admin-recording-checklist-biolyte-urine-and-csf = Analice una muestra de orina y otra de líquido cefalorraquídeo (LCR) si el laboratorio utiliza esos tipos de muestra.

admin-recording-checklist-biolyte-transfer = Antes de grabar, localice Data → Transfer en el Biolyte para enviar resultados guardados.

admin-recording-checklist-cobas-e411-host-settings = Antes de grabar, abra Utility → System → Host Communication Setting → Condition. Compruebe Protocol type y Automatic result upload. Para el tipo de protocolo cobas, establezca Send result only en Yes durante la grabación habitual.

admin-recording-checklist-iflash-communication-mode = Antes de grabar, abra Utility → System settings → LIS settings en el PC del iFlash. Use la comunicación unidireccional para la grabación habitual.

admin-recording-checklist-vidas-upload-settings = Antes de grabar, abra BCI RS232 Configuration → Link Operations en el PC del VIDAS. Compruebe que el enlace esté iniciado y Upload esté activado. Haga coincidir el modo de confirmación de Analyte con el protocolo RS232 de los ajustes de conexión. Desactive todas las opciones de CR/LF para caracteres de control individuales en BCI Link RS232 Configuration.

admin-recording-checklist-autolyser-serial-settings = Antes de grabar, abra Utility → Setup Analyzer → Serial. Compruebe que el puerto esté en Present, el protocolo en Internal y el envío de resultados <NC> activado. Si la liberación es manual, use Utility → RS232 para liberar los resultados finalizados.

admin-recording-checklist-autolyser-controls-both-ways = Organice una prueba con Send also the controls activado y otra con esa opción desactivada en Utility → Setup Analyzer → Serial. Detenga Analyte antes de cada cambio y ajuste la opción de controles de Solo grabar antes de reiniciarlo.

admin-recording-checklist-swelab-communication-settings = Antes de grabar, compruebe los ajustes de red y la conexión al SIL en Setup → Communication → Host Communication y LIS Communication.
admin-reads-bm500-result-headers-and-qc = Lee las cabeceras de resultados BM500 en UTF-8, los identificadores de mensaje largos y el indicador de control de calidad.
