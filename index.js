const buttonSubmit = document.querySelector("form");
const tasksList = document.querySelector("#tasks-list");
const tasksListButton = document.querySelector("#tasks-list-button");

buttonSubmit?.addEventListener("submit", async (s) => {
  s.preventDefault();

  const formData = new FormData(buttonSubmit);
  const data = {
    title: formData.get("title"),
  };

  await fetch("http://localhost:8080/api/v1/tasks", {
    headers: {
      "Content-Type": "application/json",
    },
    method: "POST",
    body: JSON.stringify(data),
  });
});

tasksListButton.addEventListener("click", async () => {
  const res = await fetch("http://localhost:8080/api/v1/tasks");

  if (!res.ok) {
    tasksList.innerHTML = "<p>Error al cargar las tareas</p>";
    return;
  }

  const tasks = await res.json();

  if (tasks.length === 0) {
    tasksList.innerHTML = "<p>Tareas No disponibles</p>";
    return;
  }

  for (const task of tasks) {
    tasksList.innerHTML += `<div><li>${task.title}</li> <button id=remove-${task.id}>Eliminar</button> <button id=update-${task.id}>Editar</button></div>`;
  }
});
