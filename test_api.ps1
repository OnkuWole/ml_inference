# PowerShell API Test Script for ML Inference API
# This script demonstrates how to interact with the API on Windows

$API_URL = "http://localhost:3000"

Write-Host "===== ML Inference API Test Script =====" -ForegroundColor Cyan
Write-Host ""

# Test 1: Health Check
Write-Host "1. Testing health endpoint..." -ForegroundColor Yellow
$response = Invoke-RestMethod -Uri "$API_URL/health" -Method Get
$response | ConvertTo-Json
Write-Host ""

# Test 2: Submit prediction
Write-Host "2. Submitting prediction request..." -ForegroundColor Yellow
$body = @{
    input = @(1.0, 2.0, 3.0, 4.0, 5.0)
} | ConvertTo-Json

$response = Invoke-RestMethod -Uri "$API_URL/predict" -Method Post -Body $body -ContentType "application/json"
$response | ConvertTo-Json
$REQUEST_ID = $response.request_id
Write-Host "Request ID: $REQUEST_ID" -ForegroundColor Green
Write-Host ""

# Test 3: Wait a bit for processing
Write-Host "3. Waiting for inference to complete..." -ForegroundColor Yellow
Start-Sleep -Seconds 1
Write-Host ""

# Test 4: Get result
Write-Host "4. Retrieving prediction result..." -ForegroundColor Yellow
$response = Invoke-RestMethod -Uri "$API_URL/predict/$REQUEST_ID" -Method Get
$response | ConvertTo-Json
Write-Host ""

# Test 5: Submit multiple requests
Write-Host "5. Submitting batch of requests..." -ForegroundColor Yellow
for ($i = 1; $i -le 5; $i++) {
    $body = @{
        input = @($i * 1.0, ($i + 1) * 1.0, ($i + 2) * 1.0, ($i + 3) * 1.0, ($i + 4) * 1.0)
    } | ConvertTo-Json
    
    $response = Invoke-RestMethod -Uri "$API_URL/predict" -Method Post -Body $body -ContentType "application/json"
    Write-Host "Request $i : $($response.request_id)" -ForegroundColor Green
}
Write-Host ""

# Test 6: Invalid input (wrong length)
Write-Host "6. Testing validation (wrong length)..." -ForegroundColor Yellow
try {
    $body = @{
        input = @(1.0, 2.0, 3.0)
    } | ConvertTo-Json
    
    $response = Invoke-RestMethod -Uri "$API_URL/predict" -Method Post -Body $body -ContentType "application/json"
    $response | ConvertTo-Json
} catch {
    $statusCode = $_.Exception.Response.StatusCode.value__
    $errorBody = $_.ErrorDetails.Message | ConvertFrom-Json
    Write-Host "Status Code: $statusCode" -ForegroundColor Red
    Write-Host "Error: $($errorBody.error)" -ForegroundColor Red
}
Write-Host ""

# Test 7: Invalid input (out of range)
Write-Host "7. Testing validation (out of range)..." -ForegroundColor Yellow
try {
    $body = @{
        input = @(1.0, 2.0, 3.0, 4.0, 200.0)
    } | ConvertTo-Json
    
    $response = Invoke-RestMethod -Uri "$API_URL/predict" -Method Post -Body $body -ContentType "application/json"
    $response | ConvertTo-Json
} catch {
    $statusCode = $_.Exception.Response.StatusCode.value__
    $errorBody = $_.ErrorDetails.Message | ConvertFrom-Json
    Write-Host "Status Code: $statusCode" -ForegroundColor Red
    Write-Host "Error: $($errorBody.error)" -ForegroundColor Red
}
Write-Host ""

# Test 8: Check metrics
Write-Host "8. Checking metrics..." -ForegroundColor Yellow
$response = Invoke-RestMethod -Uri "$API_URL/metrics" -Method Get
$lines = $response -split "`n"
$lines[0..20] -join "`n"
Write-Host ""

Write-Host "===== Test Complete =====" -ForegroundColor Cyan

