const form = document.querySelector("#formulario-comentario");
const nameInput = document.querySelector("#author_name");
const messageInput = document.querySelector("#message");
const websiteInput = document.querySelector("#website");
const counter = document.querySelector("#contador-caracteres");
const submitButton = document.querySelector("#boton-enviar");
const submitText = document.querySelector(".boton-enviar__texto");
const statusBox = document.querySelector("#estado-envio");

function countCharacters(value) {
  return Array.from(value).length;
}
function updateCounter() {
  if (!messageInput || !counter) return;
  counter.textContent = countCharacters(messageInput.value) + " / 600";
}
function setStatus(kind, message) {
  if (!statusBox) return;
  statusBox.hidden = false;
  statusBox.className = "estado-envio estado-envio--" + kind;
  statusBox.textContent = message;
}
function clearFieldError(input, errorElement) {
  input?.removeAttribute("aria-invalid");
  if (errorElement) {
    errorElement.hidden = true;
    errorElement.textContent = "";
  }
}
function showFieldError(input, errorElement, message) {
  input?.setAttribute("aria-invalid", "true");
  if (errorElement) {
    errorElement.hidden = false;
    errorElement.textContent = message;
  }
}
function validateForm() {
  const name = nameInput?.value.trim() ?? "";
  const message = messageInput?.value.trim() ?? "";
  const nameError = document.querySelector("#error-nombre");
  const messageError = document.querySelector("#error-comentario");
  let valido = true;

  clearFieldError(nameInput, nameError);
  clearFieldError(messageInput, messageError);

  if (countCharacters(name) < 1 || countCharacters(name) > 80) {
    showFieldError(nameInput, nameError, "Escribe tu nombre (máximo 80 caracteres).");
    valido = false;
  }
  if (countCharacters(message) < 3 || countCharacters(message) > 600) {
    showFieldError(messageInput, messageError, "El comentario debe tener entre 3 y 600 caracteres.");
    valido = false;
  }
  if (!valido) {
    setStatus("error", "Revisa los campos marcados antes de enviar.");
    (nameInput?.getAttribute("aria-invalid") ? nameInput : messageInput)?.focus();
  }
  return valido;
}

messageInput?.addEventListener("input", updateCounter);
nameInput?.addEventListener("input", () => clearFieldError(nameInput, document.querySelector("#error-nombre")));
messageInput?.addEventListener("input", () => clearFieldError(messageInput, document.querySelector("#error-comentario")));
updateCounter();

form?.addEventListener("submit", async (event) => {
  event.preventDefault();
  if (!validateForm() || !submitButton || !submitText || !nameInput || !messageInput) return;

  const originalLabel = "Enviar comentario";
  submitButton.disabled = true;
  submitButton.setAttribute("aria-busy", "true");
  submitText.textContent = "Enviando…";
  if (statusBox) statusBox.hidden = true;

  try {
    const response = await fetch("/api/comments", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        author_name: nameInput.value.trim(),
        message: messageInput.value.trim(),
        website: websiteInput?.value ?? "",
      }),
    });
    const result = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(result?.error?.message || "No se pudo enviar el comentario. Inténtalo de nuevo.");
    }
    form.reset();
    updateCounter();
    setStatus("exito", result?.message || "¡Gracias! Tu comentario fue recibido.");
  } catch (error) {
    setStatus(
      "error",
      error instanceof Error
        ? error.message
        : "No pudimos conectar con el servidor. Comprueba tu conexión e inténtalo otra vez.",
    );
  } finally {
    submitButton.disabled = false;
    submitButton.removeAttribute("aria-busy");
    submitText.textContent = originalLabel;
  }
});
