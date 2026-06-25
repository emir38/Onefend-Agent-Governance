import typer
from typing_extensions import Annotated

app = typer.Typer()

@app.command(name="run")
def intercept(command: str, context: str = ""):
    print(f"Captured: {command}")
    print(f"Context: {context}")

if __name__ == "__main__":
    app()
