import App from './App.svelte'
const form = document.getElementById('uploadForm');
const resultDiv = document.getElementById('result');
const thumbImg = document.getElementById('thumbnailImg');
const imageInput = document.getElementById('imageInput');

const app = new App({
  target: document.getElementById('app'),
})
const API_BASE = 'http://localhost:8000';

export default app
form.addEventListener('submit', async (e) => {
    e.preventDefault();
    
    const formData = new FormData();
    formData.append('file', imageInput.files[0]);

    try {
        const response = await fetch(`${API_BASE}/upload`, {
            method: 'POST',
            body: formData
        });
        const data = await response.json();
        
        thumbImg.src = `${API_BASE}${data.thumbnail_url}`;
        resultDiv.style.display = 'block';
    } catch (error) {
        console.error('Upload failed:', error);
        alert('Failed to upload image. Make sure the backend is running.');
    }
});
