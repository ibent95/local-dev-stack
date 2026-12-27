import socket

from flask import Flask, redirect, render_template, request, url_for

# Flask framework (Python). Web variant — server-rendered HTML.
app = Flask(__name__)


@app.get("/health")
def health():
    return "ok"


@app.route("/", methods=["GET", "POST"])
def root():
    name = request.form.get("name") or request.args.get("name") or ""
    return render_template("index.html", hostname=socket.gethostname(), name=name)


@app.route("/greet", methods=["POST"])
def greet():
    name = request.form.get("name") or ""
    return redirect(url_for("root", name=name))