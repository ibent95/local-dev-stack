# =============================================================================
# FastAPI — dev (uvicorn --reload) from lds/python-dev.
# =============================================================================
FROM lds/python-dev:3.14 AS dev
WORKDIR /app
COPY requirements.txt ./
RUN pip install --no-cache-dir -r requirements.txt
COPY . .
EXPOSE 8000
CMD ["uvicorn", "main:app", "--host", "0.0.0.0", "--port", "8000", "--reload"]
